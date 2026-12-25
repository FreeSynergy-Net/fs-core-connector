//! The edge of the answer: the window state and the door code convert to and from the generic forms.
//! Pattern: Conformance rows WS-1 to WS-3, DC-1 to DC-2.

use fs_core_command::{
    AnswerError, AnswerValue, CodeWord, CommandAnswer, decode_answer, encode_answer,
};
use fs_core_contract::WindowState;
use fs_core_contract::names::DoorCode;
use fs_core_value::BasicType;

const ALL: [(WindowState, &str); 4] = [
    (WindowState::Opened, "opened"),
    (WindowState::Raised, "raised"),
    (WindowState::Closed, "closed"),
    (WindowState::Reused, "reused"),
];

#[test]
fn ws_1_every_state_is_a_choice_with_its_word() {
    for (state, word) in ALL {
        let value = AnswerValue::try_from(state).unwrap();
        assert_eq!(value.kind(), BasicType::Choice);
        assert_eq!(value.text(), word);
        assert_eq!(WindowState::try_from(&value), Ok(state));
    }
}

#[test]
fn ws_2_an_output_of_another_kind_or_word_is_no_state() {
    let other_kind = AnswerValue::new(BasicType::Text, "opened").unwrap();
    assert_eq!(
        WindowState::try_from(&other_kind),
        Err(AnswerError::UnknownTag)
    );
    let other_word = AnswerValue::new(BasicType::Choice, "minimised").unwrap();
    assert_eq!(
        WindowState::try_from(&other_word),
        Err(AnswerError::UnknownTag)
    );
}

#[test]
fn ws_3_a_state_crosses_the_bytes_of_the_answer() {
    for (state, _) in ALL {
        let answer = CommandAnswer::Output(AnswerValue::try_from(state).unwrap());
        let back = decode_answer(&encode_answer(&answer).unwrap()).unwrap();
        let CommandAnswer::Output(value) = back else {
            panic!("an output answer")
        };
        assert_eq!(WindowState::try_from(&value), Ok(state));
    }
}

#[test]
fn dc_1_a_door_code_keeps_the_rule_of_the_code_word() {
    assert_eq!(DoorCode::parse("forbidden").unwrap().as_str(), "forbidden");
    for bad in ["word-unknown", "x-syntax", "Bad", ""] {
        assert_eq!(DoorCode::parse(bad), Err(AnswerError::BadName), "{bad:?}");
    }
}

#[test]
fn dc_2_a_door_code_and_a_code_word_convert_both_ways() {
    let code = DoorCode::parse("forbidden").unwrap();
    let word = CodeWord::from(code.clone());
    assert_eq!(word.as_str(), "forbidden");
    assert_eq!(DoorCode::from(word), code);
    assert_eq!(code.to_string(), "forbidden");
}
