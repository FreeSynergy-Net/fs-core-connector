//! Shared fakes of the connector rows: a checker with a made-up rule, a handler that counts, an audit that records, a fake peer lookup.
//! The connector knows no door: the real door client is proven against it in the door repo.

#![allow(dead_code)]

use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use fs_core_connector::frame::FrameError;
use fs_core_connector::{
    Accepted, Answer, Audit, Checker, ConnectionFacts, Handler, Signed, serve,
};
use fs_os_contract::PeerFacts;
use fs_core_contract::{ConnectionId};
use fs_os_contract::fake::FakeNode;
use fs_os_contract::{AwayReason, Refusal};
use fs_core_time::Ticks;

pub fn ms(millis: u64) -> Ticks {
    Ticks::since_boot(Duration::from_millis(millis))
}

pub fn peer() -> PeerFacts {
    PeerFacts {
        uid: 1000,
        pid: 42,
        started: ms(5),
    }
}

/// What a call of THIS connection must carry as stamp bytes in the made-up rule: the connection id and the pid of the peer.
pub fn stamp_for(connection: ConnectionId, peer: PeerFacts) -> Signed {
    let mut bytes = connection.as_bytes().to_vec();
    bytes.extend_from_slice(&peer.pid.to_be_bytes());
    Signed {
        bytes,
        signature: [0; 64],
    }
}

/// What the checker lets through: it can be made only by the checker.
#[derive(Debug)]
pub struct Seen(Vec<u8>);

#[derive(Clone, Copy, Debug)]
pub enum Why {
    Missing,
    Connection,
    Peer,
}

pub struct Rule;

impl Checker for Rule {
    type Verified = Seen;
    type Reason = Why;

    fn check(&self, facts: &ConnectionFacts, signed: Option<&Signed>) -> Result<Seen, Why> {
        let signed = signed.ok_or(Why::Missing)?;
        if signed.bytes.get(..16) != Some(&facts.connection.as_bytes()[..]) {
            return Err(Why::Connection);
        }
        if signed.bytes.get(16..) != Some(&facts.peer.pid.to_be_bytes()[..]) {
            return Err(Why::Peer);
        }
        Ok(Seen(signed.bytes.clone()))
    }
}

/// Counts the calls that reached it; the body says what to do.
#[derive(Default)]
pub struct Echo(pub Mutex<u32>);

impl Handler<Seen> for Echo {
    fn handle(&self, _call: &Seen, body: &[u8]) -> Answer {
        *self.0.lock().unwrap() += 1;
        match body {
            b"decline" => Answer::Refused("word-unknown"),
            b"huge" => Answer::Body(vec![0; fs_core_connector::frame::MAX_FRAME]),
            b"edge" => Answer::Body(vec![7; fs_core_connector::frame::MAX_FRAME - 1]),
            _ => Answer::Body(body.to_vec()),
        }
    }
}

#[derive(Default)]
pub struct Record(pub Mutex<Vec<String>>);

impl Audit for Record {
    fn refused(&self, _facts: &ConnectionFacts, reason: &dyn std::fmt::Debug) {
        self.0.lock().unwrap().push(format!("{reason:?}"));
    }
    fn declined(&self, _facts: &ConnectionFacts, code: &str) {
        self.0.lock().unwrap().push(format!("declined {code}"));
    }
    fn dropped(&self, _facts: &ConnectionFacts, why: &FrameError) {
        self.0.lock().unwrap().push(format!("dropped {why:?}"));
    }
}

/// A fake node whose peer answer is chosen by the test (`same_user` says whether the peer is "me"). Needs the fake cfg.
pub fn fake(answer: Result<PeerFacts, Refusal>, same_user: bool) -> FakeNode {
    let me = match &answer {
        Ok(facts) if same_user => facts.uid,
        Ok(facts) => facts.uid.wrapping_add(1),
        Err(_) => 0,
    };
    FakeNode::new(answer, Err(Refusal::Away(AwayReason::NoSuspendCount))).with_me(me)
}

pub struct Host {
    pub echo: Arc<Echo>,
    pub audit: Arc<Record>,
    pub thread: JoinHandle<Result<(), FrameError>>,
}

/// Starts a host on one end of a socket pair; the other end is the client's.
pub fn host() -> (fs_os_contract::Link, Host) {
    let (mine, theirs) = fs_os_contract::fake::link_pair().unwrap();
    let accepted: Accepted =
        fs_core_connector::accept_with_node(&fake(Ok(peer()), true), &mine).unwrap();
    let (echo, audit) = (Arc::new(Echo::default()), Arc::new(Record::default()));
    let (e, a) = (echo.clone(), audit.clone());
    let thread = std::thread::spawn(move || {
        let mut stream = mine;
        serve(&mut stream, &accepted, &Rule, &*e, &*a)
    });
    (
        theirs,
        Host {
            echo,
            audit,
            thread,
        },
    )
}
