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
        read_hello_answer(&hello_answer(7, "a-b_c.9")),
        Ok((7, "a-b_c.9".to_owned()))
    );
}

#[test]
fn a_bad_provider_name_and_a_trailing_byte_are_refused() {
    let long = "x".repeat(65);
    for bad in ["", "a b", "tä", long.as_str()] {
        assert_eq!(
            read_hello_answer(&hello_answer(7, bad)),
            Err(HelloAnswerError::BadProvider),
            "{bad:?}"
        );
    }
    assert_eq!(
        read_hello_answer(&hello_answer(7, &"x".repeat(64))),
        Ok((7, "x".repeat(64)))
    );
    let mut body = hello_answer(LEVEL, "tables");
    body.push(0);
    assert_eq!(
        read_hello_answer(&body),
        Err(HelloAnswerError::Trailing)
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
