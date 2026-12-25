//! The call framing: round trips, golden bytes, refusals, the access table and a real capnp message through the frame.

use fs_core_contract::module_capnp::module;
use fs_core_contract::{
    Access, Answer, SCHEMA_DIR, WireError, Word, encode_answer, encode_call, split_answer,
    split_call,
};

#[test]
fn every_word_round_trips() {
    for (index, word) in Word::ALL.into_iter().enumerate() {
        assert_eq!(usize::from(word.ordinal()), index);
        assert_eq!(Word::from_ordinal(word.ordinal()), Some(word));
        let body = encode_call(word, b"args");
        assert_eq!(split_call(&body), Ok((word, &b"args"[..])));
    }
    assert_eq!(Word::from_ordinal(8), None);
}

#[test]
fn words_follow_the_schema_order_and_the_data() {
    let schema = std::fs::read_to_string(format!("{SCHEMA_DIR}/module.capnp")).unwrap();
    for word in Word::ALL {
        let line = format!("{} @{} (", word.name(), word.ordinal());
        assert!(schema.contains(&line), "module.capnp has no `{line}`");
    }
    for (word, data) in Word::ALL.into_iter().zip(fs_core_contract::WORDS) {
        assert_eq!(word.name(), data.name);
        assert_eq!(word.ordinal(), data.ordinal);
    }
}

#[test]
fn golden_call_bytes() {
    assert_eq!(encode_call(Word::Invoke, b"xyz"), [0, 3, b'x', b'y', b'z']);
}

#[test]
fn calls_are_refused() {
    assert_eq!(split_call(&[]), Err(WireError::CallTooShort));
    assert_eq!(split_call(&[0]), Err(WireError::CallTooShort));
    assert_eq!(split_call(&[0, 8, 1]), Err(WireError::UnknownWord(8)));
    assert_eq!(split_call(&[1, 0, 1]), Err(WireError::UnknownWord(256)));
    assert_eq!(split_call(&[0, 3]), Err(WireError::EmptyMessage));
    assert_eq!(
        WireError::BadStatus(2).to_string(),
        "unknown answer status 2"
    );
}

#[test]
fn access_table() {
    let table = [
        (Word::Hello, Access::Read),
        (Word::Page, Access::Read),
        (Word::Blob, Access::Read),
        (Word::Invoke, Access::Write),
        (Word::Changes, Access::Read),
        (Word::Watch, Access::Read),
        (Word::Revert, Access::Write),
        (Word::Introduce, Access::Session),
    ];
    for (word, access) in table {
        assert_eq!(word.access(), access, "{}", word.name());
    }
}

#[test]
fn answers_round_trip_and_refuse() {
    assert_eq!(
        split_answer(&encode_answer(Answer::Ok(b"r"))),
        Ok(Answer::Ok(&b"r"[..]))
    );
    assert_eq!(
        split_answer(&encode_answer(Answer::Problem(b"p"))),
        Ok(Answer::Problem(&b"p"[..]))
    );
    assert_eq!(encode_answer(Answer::Ok(b"ab")), [0, b'a', b'b']);
    assert_eq!(encode_answer(Answer::Problem(b"ab")), [1, b'a', b'b']);
    assert_eq!(split_answer(&[]), Err(WireError::AnswerTooShort));
    assert_eq!(split_answer(&[2, 1]), Err(WireError::BadStatus(2)));
    assert_eq!(split_answer(&[0]), Err(WireError::EmptyMessage));
    assert_eq!(split_answer(&[1]), Err(WireError::EmptyMessage));
}

#[test]
fn a_real_capnp_message_travels_in_the_frame() {
    let mut message = capnp::message::Builder::new_default();
    {
        let mut params = message.init_root::<module::page_params::Builder>();
        params.set_form("note@1.0.0");
        params.set_scope("mine");
        params.set_limit(25);
    }
    let mut bytes = Vec::new();
    capnp::serialize::write_message(&mut bytes, &message).unwrap();
    let body = encode_call(Word::Page, &bytes);
    let (word, args) = split_call(&body).unwrap();
    assert_eq!(word, Word::Page);
    let reader =
        capnp::serialize::read_message(args, capnp::message::ReaderOptions::new()).unwrap();
    let params = reader.get_root::<module::page_params::Reader>().unwrap();
    assert_eq!(params.get_form().unwrap().to_str().unwrap(), "note@1.0.0");
    assert_eq!(params.get_scope().unwrap().to_str().unwrap(), "mine");
    assert_eq!(params.get_limit(), 25);
}
