//! Rows of the wire: frames, the hello, the call layout and the accept rules (the same-user refusals).

#![cfg(unix)]

mod support;

use std::io::Cursor;
use std::os::unix::net::UnixStream;

use fs_core_connector::frame::{FrameError, MAX_FRAME, read_frame, write_frame};
use fs_core_connector::{AcceptRefused, Hello, Message, RealPeers, accept};
use fs_core_contract::ConnectionId;
use fs_core_os::PeerError;
use support::{Fake, peer};

#[test]
fn a_frame_round_trips_and_a_clean_end_is_closed() {
    let mut wire = Vec::new();
    write_frame(&mut wire, b"abc").unwrap();
    let mut input = Cursor::new(wire);
    assert_eq!(read_frame(&mut input).unwrap(), b"abc");
    assert!(matches!(read_frame(&mut input), Err(FrameError::Closed)));
}

#[test]
fn a_length_over_the_limit_is_refused_before_anything_is_read_or_allocated() {
    let over = u32::try_from(MAX_FRAME + 1).unwrap().to_be_bytes();
    // Only the four length bytes exist: a reader that tried to fill the buffer would report Truncated, not TooLong.
    assert!(matches!(
        read_frame(&mut Cursor::new(over.to_vec())),
        Err(FrameError::TooLong)
    ));
    assert!(matches!(
        write_frame(&mut Vec::new(), &vec![0; MAX_FRAME + 1]),
        Err(FrameError::TooLong)
    ));
    assert!(write_frame(&mut Vec::new(), &vec![0; MAX_FRAME]).is_ok());
}

#[test]
fn a_short_frame_and_a_short_length_are_truncated() {
    assert!(matches!(
        read_frame(&mut Cursor::new(vec![0, 0, 0, 5, 1])),
        Err(FrameError::Truncated)
    ));
    assert!(matches!(
        read_frame(&mut Cursor::new(vec![0, 0])),
        Err(FrameError::Truncated)
    ));
}

#[test]
fn the_hello_is_one_version_byte_and_sixteen_id_bytes_and_nothing_else() {
    let id = ConnectionId::from_bytes([3; 16]);
    assert_eq!(Hello::from_bytes(&Hello(id).to_bytes()), Some(Hello(id)));
    assert!(Hello::from_bytes(&[]).is_none());
    assert!(Hello::from_bytes(&[2, 3, 3]).is_none());
    let mut other_version = Hello(id).to_bytes();
    other_version[0] = 2;
    assert!(Hello::from_bytes(&other_version).is_none());
    let mut long = Hello(id).to_bytes();
    long.push(0);
    assert!(Hello::from_bytes(&long).is_none());
}

#[test]
fn a_call_layout_is_strict() {
    assert!(Message::from_bytes(&[]).is_none());
    assert!(Message::from_bytes(&[2, 1]).is_none(), "another flag");
    assert!(
        Message::from_bytes(&[1, 0, 0]).is_none(),
        "short stamp length"
    );
    let mut over = vec![1];
    over.extend_from_slice(&5000_u32.to_be_bytes());
    over.extend_from_slice(&vec![0; 5100]);
    assert!(
        Message::from_bytes(&over).is_none(),
        "a stamp over the limit"
    );
    let mut short = vec![1];
    short.extend_from_slice(&4_u32.to_be_bytes());
    short.extend_from_slice(&[0; 10]);
    assert!(
        Message::from_bytes(&short).is_none(),
        "no room for the signature"
    );
    assert_eq!(Message::from_bytes(&[0, 7, 8]).unwrap().body, [7, 8]);
}

#[test]
fn a_peer_of_another_user_a_gone_peer_and_an_unmeasurable_peer_are_not_accepted() {
    let (socket, _other) = UnixStream::pair().unwrap();
    assert!(matches!(
        accept(&socket, &Fake(Ok(peer()), false)),
        Err(AcceptRefused::OtherUser)
    ));
    assert!(matches!(
        accept(&socket, &Fake(Err(PeerError::Gone), true)),
        Err(AcceptRefused::Unmeasurable)
    ));
    assert!(accept(&socket, &Fake(Ok(peer()), true)).is_ok());
}

#[test]
fn every_accepted_connection_has_its_own_random_id() {
    let (socket, _other) = UnixStream::pair().unwrap();
    let fake = Fake(Ok(peer()), true);
    let first = accept(&socket, &fake).unwrap().facts.connection;
    let second = accept(&socket, &fake).unwrap().facts.connection;
    assert_ne!(first, second);
    assert_ne!(first.as_bytes(), &[0; 16]);
}

#[test]
fn a_real_socket_pair_of_this_user_is_accepted_with_the_facts_of_the_kernel() {
    let (socket, _other) = UnixStream::pair().unwrap();
    let accepted = accept(&socket, &RealPeers).unwrap();
    assert_eq!(accepted.facts.peer.pid, std::process::id());
}

#[test]
fn a_reply_must_be_an_answer_or_exactly_the_one_refusal() {
    use fs_core_connector::{CallError, Client};
    let hello = Hello(ConnectionId::from_bytes([4; 16])).to_bytes();
    for (reply, refused) in [
        (vec![1], true),
        (vec![1, 5], false),
        (vec![2], false),
        (vec![], false),
    ] {
        let (client_end, mut host_end) = UnixStream::pair().unwrap();
        write_frame(&mut host_end, &hello).unwrap();
        let mut client = Client::connect(client_end).unwrap();
        // The host reads the call and answers with the reply under test.
        let host = std::thread::spawn(move || {
            read_frame(&mut host_end).unwrap();
            write_frame(&mut host_end, &reply).unwrap();
        });
        let result = client.call(None, vec![]);
        host.join().unwrap();
        match (result, refused) {
            (Err(CallError::Refused), true) | (Err(CallError::BadReply), false) => {}
            (other, _) => panic!("unexpected {other:?}"),
        }
    }
}
