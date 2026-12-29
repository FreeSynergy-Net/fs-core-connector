//! The canonical stamp bytes: round trip, every refusal, and one golden vector.

use std::time::Duration;

use fs_core_contract::canonical::{DOMAIN_TAG, StampError, VERSION, decode, encode};
use fs_core_contract::names::{HostName, ParticipantName};
use fs_core_contract::{Acting, ConnectionId, PeerFacts, Stamp, StampParts, StampProgram};
use fs_core_time::{BootId, Ticks};
use fs_core_value::{CheckedName, CommandWord, PackageName, Reference, Version};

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
        word: None,
        program: None,
        protected: Vec::new(),
    }
}

fn sample() -> Stamp {
    Stamp::from_parts(parts())
}

/// The bytes of `sample()`, field by field behind a four-byte length (see the module doc of `canonical`). The layout is the
/// one of the first draft; only the home text differs (an absolute reference now, not a bare path).
// the bytes of `sample()`: the last 12 bytes are the three empty fields of word, package id and version
const GOLDEN: &str = "020000000a706572736f6e3a6b616c00000001010000000761692d736561740000000a706572736f6e3a6f72690000000a706572736f6e3a6f726900000001010000000761692d73656174000000076f626a656374730000001066696c653a2f2f2f686f6d652f6b616c00000010abababababababababababababababab00000004000003e8000000040000109200000008000000000000006300000006626f6f742d350000000800000000000003e80000000800000000000497c800000008000000000000000c000000100102030405060708090a0b0c0d0e0f10000000000000000000000000";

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
        word: None,
        program: None,
        protected: vec![9; 64],
        ..parts()
    });
    assert_eq!(encode(&signed).unwrap(), encode(&sample()).unwrap());
    let back = decode(&encode(&signed).unwrap()).unwrap();
    assert_eq!(back.protected(), &[] as &[u8]);
}

fn asked() -> Stamp {
    Stamp::from_parts(StampParts {
        word: Some(CommandWord::parse("member-add").unwrap()),
        program: Some(StampProgram::new(
            PackageName::parse("fs-calendars").unwrap(),
            Version::parse("1.2.3").unwrap(),
        )),
        ..parts()
    })
}

fn fields(texts: &[&str]) -> Vec<u8> {
    let mut out = Vec::new();
    for text in texts {
        out.extend_from_slice(&u32::try_from(text.len()).unwrap().to_be_bytes());
        out.extend_from_slice(text.as_bytes());
    }
    out
}

/// The bytes of `sample()` without its three empty trailing fields.
fn before_them() -> Vec<u8> {
    let plain = encode(&sample()).unwrap();
    plain[..plain.len() - 12].to_vec()
}

#[test]
fn the_word_and_the_program_round_trip_and_are_appended_after_the_nonce() {
    let bytes = encode(&asked()).unwrap();
    let back = decode(&bytes).unwrap();
    assert_eq!(back, asked());
    assert_eq!(back.word().map(CheckedName::as_str), Some("member-add"));
    let program = back.program().unwrap();
    assert_eq!(program.package().as_str(), "fs-calendars");
    assert_eq!(program.version().to_string(), "1.2.3");
    // the bytes before them are the bytes of the stamp without them: the fields are appended, nothing else moved
    let mut expected = before_them();
    expected.extend(fields(&["member-add", "fs-calendars", "1.2.3"]));
    assert_eq!(bytes, expected);
}

#[test]
fn a_stamp_for_another_word_has_other_bytes() {
    // the word is part of the signed bytes: a stamp minted for a read word cannot be read as the stamp of a write word
    let read = Stamp::from_parts(StampParts {
        word: Some(CommandWord::parse("list").unwrap()),
        ..parts()
    });
    let write = Stamp::from_parts(StampParts {
        word: Some(CommandWord::parse("member-add").unwrap()),
        ..parts()
    });
    assert_ne!(encode(&read).unwrap(), encode(&write).unwrap());
    assert_ne!(encode(&read).unwrap(), encode(&sample()).unwrap());
}

#[test]
fn a_word_package_or_version_its_type_refuses_and_a_half_program_are_refused_on_reading() {
    for tail in [
        ["Not A Word", "", ""],
        ["", "Not A Package", "1.0.0"],
        ["", "fs-calendars", "not a version"],
        // a package without a version and a version without a package are no program
        ["", "fs-calendars", ""],
        ["", "", "1.0.0"],
    ] {
        let mut bytes = before_them();
        bytes.extend(fields(&tail));
        assert_eq!(decode(&bytes), Err(StampError::BadValue), "{tail:?}");
    }
}
