//! Rows of the serve loop: a call reaches the handler only with a verified stamp of THIS connection; every refusal is the same bytes.

#![cfg(all(unix, fs_core_os_fake))]

mod support;

use fs_core_connector::frame::{read_frame, write_frame};
use fs_core_connector::{CallError, Client, Message, REFUSED_REPLY};
use support::{Host, host, peer, stamp_for};

fn calls(host: &Host) -> u32 {
    *host.echo.0.lock().unwrap()
}

#[test]
fn a_stamped_call_of_this_connection_reaches_the_handler_and_is_answered() {
    let (stream, host_side) = host();
    let mut client = Client::connect(stream).unwrap();
    let stamp = stamp_for(client.connection(), peer());
    assert_eq!(client.call(Some(stamp), b"ping".to_vec()).unwrap(), b"ping");
    assert_eq!(calls(&host_side), 1);
}

#[test]
fn a_call_without_a_stamp_is_refused_and_never_reaches_the_handler() {
    let (stream, host_side) = host();
    let mut client = Client::connect(stream).unwrap();
    assert!(matches!(
        client.call(None, b"x".to_vec()),
        Err(CallError::Refused)
    ));
    assert_eq!(calls(&host_side), 0);
}

#[test]
fn a_stamp_made_for_another_connection_or_peer_is_refused() {
    let (stream, host_side) = host();
    let mut client = Client::connect(stream).unwrap();
    let (other, _keep) = host();
    let other_id = Client::connect(other).unwrap().connection();
    let wrong_connection = stamp_for(other_id, peer());
    assert!(matches!(
        client.call(Some(wrong_connection), vec![]),
        Err(CallError::Refused)
    ));
    let mut wrong_peer = peer();
    wrong_peer.pid += 1;
    let stamp = stamp_for(client.connection(), wrong_peer);
    assert!(matches!(
        client.call(Some(stamp), vec![]),
        Err(CallError::Refused)
    ));
    assert_eq!(calls(&host_side), 0);
}

#[test]
fn every_refusal_is_the_same_bytes_and_only_the_audit_knows_why() {
    let (mut stream, host_side) = host();
    let hello = read_frame(&mut stream).unwrap();
    let id = fs_core_connector::Hello::from_bytes(&hello).unwrap().0;
    let other_id = fs_core_contract::ConnectionId::from_bytes([0xEE; 16]);
    let sends = [
        Message {
            stamp: None,
            body: vec![],
        }
        .to_bytes(),
        Message {
            stamp: Some(stamp_for(other_id, peer())),
            body: vec![],
        }
        .to_bytes(),
        vec![9, 9, 9], // not the layout of a call
    ];
    for bytes in sends {
        write_frame(&mut stream, &bytes).unwrap();
        assert_eq!(read_frame(&mut stream).unwrap(), REFUSED_REPLY);
    }
    // A good call still works on the same connection after refusals.
    write_frame(
        &mut stream,
        &Message {
            stamp: Some(stamp_for(id, peer())),
            body: b"ok".to_vec(),
        }
        .to_bytes(),
    )
    .unwrap();
    assert_eq!(read_frame(&mut stream).unwrap(), [&[0][..], b"ok"].concat());
    drop(stream);
    host_side.thread.join().unwrap().unwrap();
    assert_eq!(
        *host_side.audit.0.lock().unwrap(),
        ["Missing", "Connection", "Unreadable"]
    );
}

#[test]
fn a_connection_that_breaks_inside_a_frame_is_dropped_and_audited() {
    use std::io::Write;
    let (mut stream, host_side) = host();
    read_frame(&mut stream).unwrap();
    stream.write_all(&[0, 0, 0, 9, 1, 2]).unwrap(); // announces 9 bytes, sends 2
    drop(stream);
    assert_eq!(*host_side.echo.0.lock().unwrap(), 0);
    let Host { thread, audit, .. } = host_side;
    assert!(thread.join().unwrap().is_err());
    assert_eq!(*audit.0.lock().unwrap(), ["dropped Truncated"]);
}

#[test]
fn a_clean_close_between_calls_ends_the_loop_without_error() {
    let (stream, host_side) = host();
    let client = Client::connect(stream).unwrap();
    drop(client);
    assert!(host_side.thread.join().unwrap().is_ok());
}

#[test]
fn a_declined_call_is_the_one_refusal_and_the_code_goes_only_to_the_audit() {
    let (stream, host_side) = host();
    let mut client = Client::connect(stream).unwrap();
    let id = client.connection();
    assert!(matches!(
        client.call(Some(stamp_for(id, peer())), b"decline".to_vec()),
        Err(CallError::Refused)
    ));
    drop(client);
    let Host { thread, audit, .. } = host_side;
    thread.join().unwrap().unwrap();
    assert_eq!(*audit.0.lock().unwrap(), ["declined word-unknown"]);
}

#[test]
fn an_answer_that_does_not_fit_a_frame_is_the_refusal_and_audited_and_the_connection_lives() {
    let (stream, host_side) = host();
    let mut client = Client::connect(stream).unwrap();
    let id = client.connection();
    assert!(matches!(
        client.call(Some(stamp_for(id, peer())), b"huge".to_vec()),
        Err(CallError::Refused)
    ));
    // The largest answer that fits (status byte plus body = one frame) still goes out, and the next call works.
    let edge = client
        .call(Some(stamp_for(id, peer())), b"edge".to_vec())
        .unwrap();
    assert_eq!(edge.len(), fs_core_connector::frame::MAX_FRAME - 1);
    assert_eq!(
        client
            .call(Some(stamp_for(id, peer())), b"after".to_vec())
            .unwrap(),
        b"after"
    );
    drop(client);
    let Host { thread, audit, .. } = host_side;
    thread.join().unwrap().unwrap();
    assert_eq!(*audit.0.lock().unwrap(), ["declined answer-too-long"]);
}
