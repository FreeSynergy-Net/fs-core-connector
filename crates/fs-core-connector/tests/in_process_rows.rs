//! The in-process pair and the socket path run ONE suite of rows: the same hello, the same calls, the same refusals; the stamp check
//! of the host is the same code on both, so the pair has no shortcut around the caller check.
//!
//! Pattern: Table of rows (one suite function, two transports as its input).

#![cfg(any(target_os = "linux", target_os = "android"))]

use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::Mutex;
use std::thread::JoinHandle;

use fs_core_connector::frame::FrameError;
use fs_core_connector::{
    Accepted, Answer, Audit, CallError, Checker, Client, ConnectionFacts, Handler, Signed, accept,
    in_process, serve,
};
use fs_core_contract::ConnectionId;
use fs_core_os::Link;

/// What the checker lets through; only the checker can make one.
struct Seen;

/// The made-up rule of the rows: a stamp is the connection id then the pid of the peer, as the real door binds a stamp to both.
struct Rule;

impl Checker for Rule {
    type Verified = Seen;
    type Reason = &'static str;

    fn check(
        &self,
        facts: &ConnectionFacts,
        signed: Option<&Signed>,
    ) -> Result<Seen, &'static str> {
        let signed = signed.ok_or("missing")?;
        if signed.bytes.get(..16) != Some(&facts.connection.as_bytes()[..]) {
            return Err("connection");
        }
        if signed.bytes.get(16..) != Some(&facts.peer.pid.to_be_bytes()[..]) {
            return Err("peer");
        }
        Ok(Seen)
    }
}

#[derive(Default)]
struct Echo(Mutex<u32>);

impl Handler<Seen> for Echo {
    fn handle(&self, _call: &Seen, body: &[u8]) -> Answer {
        *self.0.lock().unwrap() += 1;
        Answer::Body(body.to_vec())
    }
}

struct Quiet;

impl Audit for Quiet {
    fn refused(&self, _: &ConnectionFacts, _: &dyn std::fmt::Debug) {}
    fn declined(&self, _: &ConnectionFacts, _: &str) {}
    fn dropped(&self, _: &ConnectionFacts, _: &FrameError) {}
}

/// What a serving thread gives back: the calls that reached the handler and how the loop ended.
type Served = JoinHandle<(u32, Result<(), FrameError>)>;

/// A transport: the client end, the facts the host measured, and the thread that serves (it ends when the client is dropped).
struct Wire {
    client: Client<Link>,
    peer_pid: u32,
    served: Served,
}

fn serve_on(
    mut link: Link,
    accepted: Accepted,
) -> (u32, JoinHandle<(u32, Result<(), FrameError>)>) {
    let pid = accepted.facts().peer.pid;
    let thread = std::thread::spawn(move || {
        let echo = Echo::default();
        let result = serve(&mut link, &accepted, &Rule, &echo, &Quiet);
        let calls = *echo.0.lock().unwrap();
        (calls, result)
    });
    (pid, thread)
}

/// The pair of this process.
fn pair() -> Wire {
    let (host, client) = in_process().unwrap();
    let accepted = *host.accepted();
    let pid = accepted.facts().peer.pid;
    let served = std::thread::spawn(move || {
        let echo = Echo::default();
        let result = host.serve(&Rule, &echo, &Quiet);
        (*echo.0.lock().unwrap(), result)
    });
    Wire {
        client: Client::connect(client).unwrap(),
        peer_pid: pid,
        served,
    }
}

/// The socket path: a listener on a path, a connect, the host end accepted and served like any peer.
fn socket() -> Wire {
    // a relative path: a socket path is limited to about 100 bytes and the target folder of a runner is deeper than that
    let path = std::path::PathBuf::from(format!(
        "rows-{}-{}.sock",
        std::process::id(),
        std::thread::current()
            .name()
            .unwrap_or("t")
            .replace("::", "-")
    ));
    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path).unwrap();
    let client = UnixStream::connect(&path).unwrap();
    let (host, _) = listener.accept().unwrap();
    let link = fs_core_os::local_link(host);
    let accepted = accept(&link).unwrap();
    let (pid, served) = serve_on(link, accepted);
    std::fs::remove_file(&path).unwrap();
    Wire {
        client: Client::connect(fs_core_os::local_link(client)).unwrap(),
        peer_pid: pid,
        served,
    }
}

fn stamp(connection: ConnectionId, pid: u32) -> Signed {
    let mut bytes = connection.as_bytes().to_vec();
    bytes.extend_from_slice(&pid.to_be_bytes());
    Signed {
        bytes,
        signature: [0; 64],
    }
}

/// The suite: every transport must give these answers.
fn suite(make: fn() -> Wire) {
    // a stamped call of this connection reaches the handler and is answered
    let mut wire = make();
    let id = wire.client.connection();
    let ok = stamp(id, wire.peer_pid);
    assert_eq!(
        wire.client.call(Some(ok), b"ping".to_vec()).unwrap(),
        b"ping"
    );
    // no stamp, a stamp of another peer, a stamp of another connection: the one refusal, the handler is never reached
    assert!(matches!(
        wire.client.call(None, b"x".to_vec()),
        Err(CallError::Refused)
    ));
    let wrong_peer = stamp(id, wire.peer_pid.wrapping_add(1));
    assert!(matches!(
        wire.client.call(Some(wrong_peer), vec![]),
        Err(CallError::Refused)
    ));
    let other = ConnectionId::from_bytes([0xEE; 16]);
    let wrong_connection = stamp(other, wire.peer_pid);
    assert!(matches!(
        wire.client.call(Some(wrong_connection), vec![]),
        Err(CallError::Refused)
    ));
    // the host ended cleanly with exactly the one call that held
    let Wire { client, served, .. } = wire;
    drop(client);
    let (calls, result) = served.join().unwrap();
    assert_eq!(calls, 1);
    assert!(result.is_ok());
    // a connection id is fresh per connection and never zero
    let first = make();
    let second = make();
    assert_ne!(first.client.connection(), second.client.connection());
    assert_ne!(first.client.connection().as_bytes(), &[0; 16]);
}

#[test]
fn the_pair_in_this_process_answers_the_suite() {
    suite(pair);
}

#[test]
fn the_socket_path_answers_the_same_suite() {
    suite(socket);
}

#[test]
fn the_host_end_of_the_pair_carries_the_facts_of_this_process() {
    let wire = pair();
    assert_eq!(wire.peer_pid, std::process::id());
}
