//! The answer of `hello`: the writer and the reader agree, a problem and a broken body are refused.
//!
//! Pattern: Table of rows.

use fs_core_contract::{
    Answer, HelloAnswerError, LEVEL, WireError, encode_answer, hello_answer, read_hello_answer,
};

#[test]
fn the_answer_of_a_module_is_read_back() {
    let body = hello_answer(LEVEL, "tables");
    assert_eq!(body[0], 0, "an Ok answer");
    assert_eq!(read_hello_answer(&body), Ok((LEVEL, "tables".to_owned())));
    assert_eq!(
        read_hello_answer(&hello_answer(7, "")),
        Ok((7, String::new()))
    );
}

#[test]
fn a_problem_an_empty_body_and_a_foreign_message_are_refused() {
    assert_eq!(
        read_hello_answer(&encode_answer(Answer::Problem(&[1, 2, 3]))),
        Err(HelloAnswerError::Problem)
    );
    assert_eq!(
        read_hello_answer(&[]),
        Err(HelloAnswerError::Wire(WireError::AnswerTooShort))
    );
    assert_eq!(
        read_hello_answer(&encode_answer(Answer::Ok(&[9, 9, 9, 9]))),
        Err(HelloAnswerError::Unreadable)
    );
}
