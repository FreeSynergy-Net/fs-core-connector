//! Accepting a connection with the REAL node of this build: the kernel's facts of a real socket pair, a fresh id per connection.
//!
//! Pattern: Table of rows - no fake, so these rows run in the normal test pass; the rows with a scripted peer need the fake cfg.

#![cfg(unix)]

use std::os::unix::net::UnixStream;

use fs_core_connector::accept;

#[cfg(any(target_os = "linux", target_os = "android"))]
#[test]
fn a_real_socket_pair_of_this_user_is_accepted_with_the_facts_of_the_kernel() {
    let (socket, _other) = UnixStream::pair().unwrap();
    let accepted = accept(&socket, fs_core_os::this_node()).unwrap();
    assert_eq!(accepted.facts.peer.pid, std::process::id());
}

#[cfg(any(target_os = "linux", target_os = "android"))]
#[test]
fn every_accepted_connection_gets_a_fresh_non_zero_id() {
    let (socket, _other) = UnixStream::pair().unwrap();
    let first = accept(&socket, fs_core_os::this_node())
        .unwrap()
        .facts
        .connection;
    let second = accept(&socket, fs_core_os::this_node())
        .unwrap()
        .facts
        .connection;
    assert_ne!(first, second);
    assert_ne!(first.as_bytes(), &[0; 16]);
}

/// A family whose node has no peer part refuses every connection (fail closed): the root node answers every part away.
#[test]
fn a_node_without_a_peer_part_refuses_the_connection() {
    let (socket, _other) = UnixStream::pair().unwrap();
    let refused = accept(&socket, &fs_core_os::RootNode).unwrap_err();
    assert_eq!(refused, fs_core_connector::AcceptRefused::Unmeasurable);
}
