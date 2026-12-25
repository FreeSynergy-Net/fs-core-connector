//! The answer of a command: golden bytes, round trips, refusals and the refusal codes.

use fs_core_command::CommandError;
use fs_core_contract::command_answer::{
    ANSWER_DOMAIN_TAG, AnswerError, CommandAnswer, Refusal, RefusalCode, WindowState,
    decode_answer, encode_answer,
};
use fs_core_contract::names::{DoorCode, FormatName};
use fs_core_value::ObjectId;

const ID: &str = "01934f5e-7b3c-7a11-8c2d-123456789abc";
const ID_HEX: &str = "01934f5e7b3c7a118c2d123456789abc";

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
        .collect()
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

fn id() -> ObjectId {
    ID.parse().unwrap()
}

fn answers() -> Vec<(CommandAnswer, String)> {
    let tag = format!("0100000013{}", hex(ANSWER_DOMAIN_TAG.as_bytes()));
    let refused = |code: RefusalCode, detail: Option<&str>| {
        CommandAnswer::Refused(Refusal {
            code,
            detail: detail.map(str::to_owned),
        })
    };
    vec![
        (CommandAnswer::Record(id()), format!("{tag}00{ID_HEX}")),
        (CommandAnswer::Object(id()), format!("{tag}01{ID_HEX}")),
        (
            CommandAnswer::WindowState(WindowState::Reused),
            format!("{tag}0203"),
        ),
        (
            refused(RefusalCode::WordUnknown, None),
            format!("{tag}030000000c776f72642d756e6b6e6f776e0000000000"),
        ),
        (
            refused(
                RefusalCode::FormatSyntax(FormatName::parse("markdown").unwrap()),
                Some("a"),
            ),
            format!(
                "{tag}0300000010{}0100000001{}",
                hex(b"markdown-syntax"),
                "61"
            )
            .replace("0300000010", "030000000f"),
        ),
        (
            refused(
                RefusalCode::Door(DoorCode::parse("forbidden").unwrap()),
                None,
            ),
            format!("{tag}030000000966{}0000000000", hex(b"orbidden")),
        ),
    ]
}

#[test]
fn golden_answers_and_round_trips() {
    for (answer, want) in answers() {
        let bytes = encode_answer(&answer).unwrap();
        assert_eq!(hex(&bytes), want);
        assert_eq!(decode_answer(&bytes).unwrap(), answer);
        for cut in 0..bytes.len() {
            assert!(decode_answer(&bytes[..cut]).is_err(), "cut at {cut}");
        }
        let mut more = bytes;
        more.push(0);
        assert_eq!(
            decode_answer(&more),
            Err(AnswerError::Read(CommandError::TrailingBytes))
        );
    }
}

#[test]
fn answer_refusals() {
    let good = unhex(&answers()[2].1);
    let mut bytes = good.clone();
    bytes[0] = 9;
    assert_eq!(
        decode_answer(&bytes),
        Err(AnswerError::Read(CommandError::WrongVersion))
    );
    let mut bytes = good.clone();
    let last = bytes.len() - 1;
    bytes[last] = 9;
    assert_eq!(decode_answer(&bytes), Err(AnswerError::UnknownTag));
    let mut bytes = good;
    let tag_at = bytes.len() - 2;
    bytes[tag_at] = 7;
    assert_eq!(decode_answer(&bytes), Err(AnswerError::UnknownTag));
    let long = CommandAnswer::Refused(Refusal {
        code: RefusalCode::WordUnknown,
        detail: Some("x".repeat(1025)),
    });
    assert_eq!(encode_answer(&long), Err(AnswerError::DetailTooLong));
    let ok = CommandAnswer::Refused(Refusal {
        code: RefusalCode::WordUnknown,
        detail: Some("x".repeat(1024)),
    });
    assert!(decode_answer(&encode_answer(&ok).unwrap()).is_ok());
}

#[test]
fn refusal_codes_read_back_as_written() {
    for text in [
        "word-unknown",
        "markdown-syntax",
        "html-fs-object-syntax",
        "forbidden",
    ] {
        assert_eq!(RefusalCode::parse(text).unwrap().as_text(), text);
    }
    assert!(matches!(
        RefusalCode::parse("markdown-syntax"),
        Ok(RefusalCode::FormatSyntax(_))
    ));
    assert!(matches!(
        RefusalCode::parse("forbidden"),
        Ok(RefusalCode::Door(_))
    ));
    assert!(RefusalCode::parse("Bad Code").is_err());
    assert!(RefusalCode::parse("-syntax").is_err());
    assert!(DoorCode::parse("word-unknown").is_err());
    assert!(DoorCode::parse("x-syntax").is_err());
}
