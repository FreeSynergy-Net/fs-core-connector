//! The door stamp shapes: words, names and the plain data.
use std::time::Duration;

use fs_core_contract::names::{HostName, ParticipantName, SeatKind};
use fs_core_contract::{
    ACTING_WORDS, Acting, ActorId, BootId, ConnectionId, PeerFacts, Stamp, StampParts, Ticks,
    TicksSource,
};
use fs_core_value::{CheckedName, PartyKind, PersonRef, Reference, ValueProblem};

#[test]
fn acting_has_four_words_and_refuses_the_rest() {
    assert_eq!(ACTING_WORDS, ["person", "ai", "machine", "run"]);
    for word in ACTING_WORDS {
        assert_eq!(Acting::from_word(word).map(Acting::word), Ok(*word));
    }
    for other in ["", "Person", "AI", "robot", "run ", "bot"] {
        assert_eq!(
            Acting::from_word(other),
            Err(ValueProblem::NotInList),
            "{other:?}"
        );
    }
}

#[test]
fn only_the_ai_acting_is_an_ai() {
    assert!(Acting::Ai.is_ai());
    for acting in [Acting::Person, Acting::Machine, Acting::Run] {
        assert!(!acting.is_ai());
    }
}

#[test]
fn a_participant_name_is_lower_case_with_single_separators() {
    for ok in ["claude-1", "a", "net.ai_x", "a1"] {
        assert_eq!(ParticipantName::parse(ok).unwrap().as_str(), ok);
    }
    for bad in ["Claude", "-a", "a-", "a--b", "a._b", " a", "a b", "é"] {
        assert_eq!(
            ParticipantName::parse(bad),
            Err(ValueProblem::Character),
            "{bad:?}"
        );
    }
    assert_eq!(ParticipantName::parse(""), Err(ValueProblem::Empty));
    assert_eq!(
        ParticipantName::parse(&"a".repeat(65)),
        Err(ValueProblem::TooLong)
    );
    assert_eq!(
        ParticipantName::from_spelling(" Claude-1 ")
            .unwrap()
            .as_str(),
        "claude-1"
    );
}

#[test]
fn a_seat_kind_and_a_host_name_are_kebab_words() {
    assert!(SeatKind::parse("ai").is_ok() && HostName::parse("object-host").is_ok());
    for bad in ["Ai", "a.b", "a_b", "-a", "a--b", ""] {
        assert!(
            SeatKind::parse(bad).is_err() && HostName::parse(bad).is_err(),
            "{bad:?}"
        );
    }
}

fn person(id: &str) -> PersonRef {
    PersonRef {
        id: Reference::parse(id).unwrap(),
        kind: PartyKind::Person,
        frozen_copy: None,
    }
}

#[test]
fn a_seat_named_like_a_person_is_not_that_person() {
    let who = person("urn:uuid:0192f5a0-7b1c-7cde-8f00-123456789abc");
    let seat = ActorId::seat(
        ParticipantName::parse("claude-1").unwrap(),
        SeatKind::parse("ai").unwrap(),
    );
    assert_ne!(ActorId::Person(who.clone()), seat);
    assert_eq!(ActorId::Person(who.clone()), ActorId::Person(who));
    let other_kind = ActorId::seat(
        ParticipantName::parse("claude-1").unwrap(),
        SeatKind::parse("bot").unwrap(),
    );
    assert_ne!(seat, other_kind);
}

#[test]
fn a_boot_id_is_one_clean_line() {
    for ok in ["a", "0190-ABC-def", &"a".repeat(64)] {
        assert_eq!(BootId::parse(ok).unwrap().to_string(), ok);
    }
    assert_eq!(BootId::parse(""), Err(ValueProblem::Empty));
    assert_eq!(BootId::parse(&"a".repeat(65)), Err(ValueProblem::TooLong));
    for bad in ["a b", "a_b", "a\n", "a.b", "é", "a/b"] {
        assert_eq!(BootId::parse(bad), Err(ValueProblem::Character), "{bad:?}");
    }
    assert_ne!(BootId::parse("A"), BootId::parse("a"), "case counts");
}

#[test]
fn ticks_order_and_add_without_wrapping() {
    let (a, b) = (
        Ticks::since_boot(Duration::from_secs(1)),
        Ticks::since_boot(Duration::from_secs(2)),
    );
    assert!(a < b);
    assert_eq!(a.checked_add(Duration::from_secs(1)), Some(b));
    assert_eq!(
        Ticks::since_boot(Duration::MAX).checked_add(Duration::from_nanos(1)),
        None
    );
    assert_eq!(b.elapsed(), Duration::from_secs(2));
}

fn parts() -> StampParts {
    StampParts {
        caller: Reference::parse("urn:uuid:0192f5a0-7b1c-7cde-8f00-123456789abc").unwrap(),
        acting: Acting::Ai,
        seat: Some(ParticipantName::parse("claude-1").unwrap()),
        delegated: Some(Reference::parse("urn:uuid:0192f5a0-7b1c-7cde-8f00-123456789abd").unwrap()),
        audience: HostName::parse("object-host").unwrap(),
        home: None,
        peer: PeerFacts {
            uid: 1000,
            pid: 42,
            started: Ticks::since_boot(Duration::from_secs(5)),
        },
        connection: ConnectionId::from_bytes([9; 16]),
        boot: BootId::parse("boot-1").unwrap(),
        issued: Ticks::since_boot(Duration::from_secs(10)),
        expiry: Ticks::since_boot(Duration::from_secs(310)),
        rights_epoch: 7,
        nonce: vec![1, 2, 3],
        protected: vec![4, 5],
    }
}

#[test]
fn a_stamp_reads_back_what_it_was_made_of() {
    let stamp = Stamp::from_parts(parts());
    assert_eq!(stamp.parts(), &parts());
    assert_eq!(stamp.acting(), Acting::Ai);
    assert!(stamp.acting().is_ai());
    assert_eq!(stamp.seat().map(ParticipantName::as_str), Some("claude-1"));
    assert!(stamp.delegated().is_some() && stamp.home().is_none());
    assert_eq!(stamp.audience().as_str(), "object-host");
    assert_eq!((stamp.peer().uid, stamp.peer().pid), (1000, 42));
    assert_eq!(stamp.connection().as_bytes(), &[9; 16]);
    assert_eq!(stamp.boot().as_str(), "boot-1");
    assert!(stamp.issued() < stamp.expiry());
    assert_eq!(
        (stamp.rights_epoch(), stamp.nonce(), stamp.protected()),
        (7, &[1, 2, 3][..], &[4, 5][..])
    );
    assert_eq!(stamp.caller(), &parts().caller);
}

#[test]
fn stamps_differ_in_every_field_that_binds_them() {
    let base = Stamp::from_parts(parts());
    let mut other = parts();
    other.connection = ConnectionId::from_bytes([8; 16]);
    assert_ne!(base, Stamp::from_parts(other));
    let mut other = parts();
    other.audience = HostName::parse("settings-host").unwrap();
    assert_ne!(base, Stamp::from_parts(other));
    let mut other = parts();
    other.rights_epoch = 8;
    assert_ne!(base, Stamp::from_parts(other));
}

struct Counter(Option<u64>);

impl TicksSource for Counter {
    fn boot(&self) -> Option<BootId> {
        self.0.map(|_| BootId::parse("boot-1").unwrap())
    }

    fn now(&self) -> Option<Ticks> {
        self.0.map(|s| Ticks::since_boot(Duration::from_secs(s)))
    }
}

#[test]
fn a_ticks_source_without_a_counter_answers_none_and_works_as_an_object() {
    let none: Box<dyn TicksSource> = Box::new(Counter(None));
    assert!(none.boot().is_none() && none.now().is_none());
    let some: Box<dyn TicksSource> = Box::new(Counter(Some(3)));
    assert_eq!(some.now().map(Ticks::elapsed), Some(Duration::from_secs(3)));
    assert_eq!(
        some.boot().map(|b| b.to_string()),
        Some("boot-1".to_owned())
    );
}
