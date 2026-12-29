//! The canonical stamp bytes: every refusal.
//! The canonical stamp bytes: round trip, every refusal, and one golden vector.

use std::time::Duration;

use fs_core_contract::canonical::{MAX_FIELD, StampError, decode, encode};
use fs_core_contract::names::{HostName, ParticipantName};
use fs_core_contract::{Acting, ConnectionId, PeerFacts, Stamp, StampParts};
use fs_core_time::{BootId, Ticks};
use fs_core_value::{CheckedName, Reference};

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

#[test]
fn a_wrong_version_is_refused() {
    let mut bytes = encode(&sample()).unwrap();
    for wrong in [0, 1, 3] {
        bytes[0] = wrong;
        assert_eq!(decode(&bytes), Err(StampError::WrongVersion));
    }
    assert_eq!(decode(&[]), Err(StampError::Truncated));
}

#[test]
fn a_truncated_stamp_is_refused_at_every_cut() {
    let bytes = encode(&sample()).unwrap();
    for cut in 1..bytes.len() {
        assert_eq!(
            decode(&bytes[..cut]),
            Err(StampError::Truncated),
            "cut at {cut}"
        );
    }
}

#[test]
fn trailing_bytes_are_refused() {
    let mut bytes = encode(&sample()).unwrap();
    bytes.push(0);
    assert_eq!(decode(&bytes), Err(StampError::TrailingBytes));
}

#[test]
fn an_over_long_field_is_refused_both_ways() {
    let stamp = Stamp::from_parts(StampParts {
        nonce: vec![0; MAX_FIELD + 1],
        ..parts()
    });
    assert_eq!(encode(&stamp), Err(StampError::FieldTooLong));
    let mut bytes = encode(&sample()).unwrap();
    let at = 1 + 4 + "person:kal".len();
    bytes[at..at + 4].copy_from_slice(&u32::MAX.to_be_bytes());
    assert_eq!(decode(&bytes), Err(StampError::FieldTooLong));
}

#[test]
fn a_field_of_the_wrong_size_is_refused() {
    let mut bytes = encode(&sample()).unwrap();
    // the connection id field starts after caller, acting, seat, delegated, principal, audience and home
    let at = 1
        + (4 + 10)
        + (4 + 1)
        + (4 + 7)
        + (4 + 10)
        + (4 + 10)
        + (4 + 1)
        + (4 + 7)
        + (4 + 7)
        + (4 + 16);
    bytes[at..at + 4].copy_from_slice(&15u32.to_be_bytes());
    bytes.remove(at + 4);
    assert_eq!(decode(&bytes), Err(StampError::WrongFieldSize));
}

#[test]
fn text_must_be_text() {
    let mut bytes = encode(&sample()).unwrap();
    bytes[1 + 4] = 0xFF;
    assert_eq!(decode(&bytes), Err(StampError::NotText));
}

#[test]
fn a_value_its_type_refuses_is_refused_on_reading() {
    // caller: a relative text is no reference; seat: upper case is no participant name; audience: no kebab word.
    for (field_start, bad) in [
        (1, "person-kal".to_owned()),
        (1 + (4 + 10) + (4 + 1), "AI-SEAT".to_owned()),
        // principal: a relative text is no reference
        (
            1 + (4 + 10) + (4 + 1) + (4 + 7) + (4 + 10),
            "person-ori".to_owned(),
        ),
        (
            1 + (4 + 10) + (4 + 1) + (4 + 7) + (4 + 10) + (4 + 10) + (4 + 1) + (4 + 7),
            "OBJECTS".to_owned(),
        ),
    ] {
        let mut bytes = encode(&sample()).unwrap();
        let old =
            u32::from_be_bytes(bytes[field_start..field_start + 4].try_into().unwrap()) as usize;
        assert_eq!(old, bad.len(), "the replacement keeps the length");
        bytes[field_start + 4..field_start + 4 + old].copy_from_slice(bad.as_bytes());
        assert_eq!(decode(&bytes), Err(StampError::BadValue), "{bad:?}");
    }
}

#[test]
fn ticks_that_are_not_whole_milliseconds_have_no_canonical_form() {
    let stamp = Stamp::from_parts(StampParts {
        issued: Ticks::since_boot(Duration::new(0, 1_500_000)),
        ..parts()
    });
    assert_eq!(encode(&stamp), Err(StampError::BadValue));
}

#[test]
fn the_boot_id_is_one_to_sixty_four_plain_characters() {
    // the type refuses a bad boot id, so a stamp cannot hold one; the wire is refused when read
    let at = 1
        + (4 + 10)
        + (4 + 1)
        + (4 + 7)
        + (4 + 10)
        + (4 + 10)
        + (4 + 1)
        + (4 + 7)
        + (4 + 7)
        + (4 + 16)
        + (4 + 16)
        + 8
        + 8
        + 12;
    for bad in ["", "has space", "\u{fc}n\u{ef}", &"a".repeat(65)] {
        let mut bytes = encode(&sample()).unwrap()[..at].to_vec();
        bytes.extend_from_slice(&u32::try_from(bad.len()).unwrap().to_be_bytes());
        bytes.extend_from_slice(bad.as_bytes());
        bytes.extend_from_slice(&encode(&sample()).unwrap()[at + 4 + "boot-5".len()..]);
        assert_eq!(decode(&bytes), Err(StampError::BadBootId), "{bad:?}");
    }
    let stamp = Stamp::from_parts(StampParts {
        boot: BootId::parse(&"a".repeat(64)).unwrap(),
        ..parts()
    });
    assert!(decode(&encode(&stamp).unwrap()).is_ok());
}

fn with_nonce(length: usize) -> Stamp {
    Stamp::from_parts(StampParts {
        nonce: vec![7; length],
        ..parts()
    })
}

#[test]
fn only_a_sixteen_byte_nonce_is_accepted_on_encode() {
    for bad in [0, 15, 17] {
        assert_eq!(encode(&with_nonce(bad)), Err(StampError::BadNonce), "{bad}");
    }
    assert!(encode(&with_nonce(16)).is_ok());
}

#[test]
fn only_a_sixteen_byte_nonce_is_accepted_on_decode() {
    // the nonce is followed by the three empty fields of word, package id and version: rewrite its length prefix and body
    let good = encode(&sample()).unwrap();
    let at = good.len() - 12 - (4 + 16);
    for bad in [0usize, 15, 17] {
        let mut bytes = good[..at].to_vec();
        bytes.extend_from_slice(&u32::try_from(bad).unwrap().to_be_bytes());
        bytes.extend(std::iter::repeat_n(7u8, bad));
        assert_eq!(decode(&bytes), Err(StampError::BadNonce), "{bad}");
    }
    let mut bytes = good[..at].to_vec();
    bytes.extend_from_slice(&16u32.to_be_bytes());
    bytes.extend_from_slice(&[7; 16]);
    bytes.extend_from_slice(&[0; 12]);
    assert_eq!(decode(&bytes).unwrap(), with_nonce(16));
}

#[test]
fn a_stamp_without_a_principal_is_refused_on_reading() {
    // the principal field is required: an empty one is no reference
    let bytes = encode(&sample()).unwrap();
    let at = 1 + (4 + 10) + (4 + 1) + (4 + 7) + (4 + 10);
    let mut cut = bytes[..at].to_vec();
    cut.extend_from_slice(&0u32.to_be_bytes());
    cut.extend_from_slice(&bytes[at + 4 + 10..]);
    assert_eq!(decode(&cut), Err(StampError::BadValue));
}

#[test]
fn an_origin_that_is_a_run_has_no_canonical_form_and_is_refused_on_reading() {
    let stamp = Stamp::from_parts(StampParts {
        origin_acting: Acting::Run,
        ..parts()
    });
    assert_eq!(encode(&stamp), Err(StampError::BadOrigin));
    // the origin acting byte follows the principal: caller, acting, seat, delegated, principal
    let at = 1 + (4 + 10) + (4 + 1) + (4 + 7) + (4 + 10) + (4 + 10) + 4;
    let mut bytes = encode(&sample()).unwrap();
    bytes[at] = 3;
    assert_eq!(decode(&bytes), Err(StampError::BadOrigin));
    bytes[at] = 9;
    assert_eq!(decode(&bytes), Err(StampError::UnknownActing));
}

#[test]
fn an_origin_seat_that_is_no_participant_name_is_refused_on_reading() {
    let at = 1 + (4 + 10) + (4 + 1) + (4 + 7) + (4 + 10) + (4 + 10) + (4 + 1);
    let mut bytes = encode(&sample()).unwrap();
    bytes[at + 4..at + 4 + 7].copy_from_slice(b"AI-SEAT");
    assert_eq!(decode(&bytes), Err(StampError::BadValue));
}
