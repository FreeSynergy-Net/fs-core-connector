//! The canonical stamp bytes: round trip, every refusal, and one golden vector.

use std::time::Duration;

use fs_core_contract::canonical::{DOMAIN_TAG, StampError, VERSION, decode, encode};
use fs_core_contract::names::{HostName, ParticipantName};
use fs_core_contract::{Acting, ConnectionId, Stamp, StampParts};
use fs_core_time::{BootId, Ticks};
use fs_core_value::{CheckedName, Reference};
use fs_os_contract::PeerFacts;

fn ticks(millis: u64) -> Ticks {
    Ticks::since_boot(Duration::from_millis(millis))
}

fn parts() -> StampParts {
    StampParts {
        caller: Reference::parse("person:kal").unwrap(),
        acting: Acting::Ai,
        seat: Some(ParticipantName::parse("ai-seat").unwrap()),
        delegated: Some(Reference::parse("person:ori").unwrap()),
        principal: Reference::parse("person:ori").unwrap(),
        origin_acting: Acting::Ai,
        origin_seat: Some(ParticipantName::parse("ai-seat").unwrap()),
        audience: HostName::parse("objects").unwrap(),
        home: Some(Reference::parse("file:///home/kal").unwrap()),
        peer: PeerFacts {
            uid: 1000,
            pid: 4242,
            started: ticks(99),
        },
        connection: ConnectionId::from_bytes([0xAB; 16]),
        boot: BootId::parse("boot-5").unwrap(),
        issued: ticks(1_000),
        expiry: ticks(301_000),
        rights_epoch: 12,
        nonce: (1..=16).collect(),
        protected: Vec::new(),
    }
}

fn sample() -> Stamp {
    Stamp::from_parts(parts())
}

/// The bytes of `sample()`, field by field behind a four-byte length (see the module doc of `canonical`). The layout is the
/// one of the first draft; only the home text differs (an absolute reference now, not a bare path).
const GOLDEN: &str = "020000000a706572736f6e3a6b616c00000001010000000761692d736561740000000a706572736f6e3a6f72690000000a706572736f6e3a6f726900000001010000000761692d73656174000000076f626a656374730000001066696c653a2f2f2f686f6d652f6b616c00000010abababababababababababababababab00000004000003e8000000040000109200000008000000000000006300000006626f6f742d350000000800000000000003e80000000800000000000497c800000008000000000000000c000000100102030405060708090a0b0c0d0e0f10";

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

#[test]
fn it_round_trips() {
    let bytes = encode(&sample()).unwrap();
    assert_eq!(bytes[0], VERSION);
    assert_eq!(decode(&bytes).unwrap(), sample());
}

#[test]
fn absent_seat_delegate_and_home_are_empty_fields_and_read_back_absent() {
    let stamp = Stamp::from_parts(StampParts {
        seat: None,
        delegated: None,
        home: None,
        ..parts()
    });
    let back = decode(&encode(&stamp).unwrap()).unwrap();
    assert_eq!(back, stamp);
    assert!(back.seat().is_none() && back.delegated().is_none() && back.home().is_none());
}

#[test]
fn every_acting_round_trips_and_an_unknown_one_is_refused() {
    for acting in [Acting::Person, Acting::Ai, Acting::Machine, Acting::Run] {
        let stamp = Stamp::from_parts(StampParts { acting, ..parts() });
        assert_eq!(decode(&encode(&stamp).unwrap()).unwrap().acting(), acting);
    }
    let mut bytes = encode(&sample()).unwrap();
    let at = 1 + 4 + "person:kal".len() + 4;
    bytes[at] = 4;
    assert_eq!(decode(&bytes), Err(StampError::UnknownActing));
}

#[test]
fn the_bytes_are_deterministic_and_stable() {
    let bytes = encode(&sample()).unwrap();
    assert_eq!(bytes, encode(&sample()).unwrap());
    assert_eq!(
        hex(&bytes),
        GOLDEN,
        "the canonical form changed: that is a new version"
    );
    assert_eq!(DOMAIN_TAG, "fs-door-stamp/2");
}

#[test]
fn the_signature_is_not_part_of_the_bytes() {
    let signed = Stamp::from_parts(StampParts {
        protected: vec![9; 64],
        ..parts()
    });
    assert_eq!(encode(&signed).unwrap(), encode(&sample()).unwrap());
    let back = decode(&encode(&signed).unwrap()).unwrap();
    assert_eq!(back.protected(), &[] as &[u8]);
}
