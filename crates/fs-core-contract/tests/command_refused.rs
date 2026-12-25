//! The command: every refusal of the decoder and of the builder at the wire, truncation at every cut.

use fs_core_contract::command::{
    Command, CommandError, FrontendName, Mode, ParamName, Target, decode, encode,
};
use fs_kernel_types::{CheckedName, CommandWord, ModuleName, ProgramName};

const ID: &str = "01934f5e-7b3c-7a11-8c2d-123456789abc";
fn param(name: &str, value: &str) -> (ParamName, String) {
    (ParamName::parse(name).unwrap(), value.to_owned())
}

fn command() -> Command {
    let target = Target::Program {
        name: ProgramName::parse("calendars").unwrap(),
        frontend: Some(FrontendName::parse("compact").unwrap()),
    };
    Command::new(Mode::Act, target, vec![param("b", "2"), param("a", "1")]).unwrap()
}

fn word_bytes() -> Vec<u8> {
    let target = Target::Word {
        module: ModuleName::parse("event").unwrap(),
        word: CommandWord::parse("create").unwrap(),
    };
    encode(&Command::new(Mode::Render, target, vec![param("a", "1")]).unwrap()).unwrap()
}

#[test]
fn a_cut_at_every_point_is_refused() {
    for bytes in [encode(&command()).unwrap(), word_bytes()] {
        for cut in 0..bytes.len() {
            assert!(decode(&bytes[..cut]).is_err(), "cut at {cut}");
        }
    }
}

#[test]
fn trailing_bytes_are_refused() {
    let mut bytes = encode(&command()).unwrap();
    bytes.push(0);
    assert_eq!(decode(&bytes), Err(CommandError::TrailingBytes));
}

#[test]
fn a_wrong_version_and_a_wrong_domain_are_refused() {
    let mut bytes = encode(&command()).unwrap();
    bytes[0] = 2;
    assert_eq!(decode(&bytes), Err(CommandError::WrongVersion));
    let mut bytes = encode(&command()).unwrap();
    bytes[5 + 11] = b'2';
    assert_eq!(decode(&bytes), Err(CommandError::WrongDomain));
}

#[test]
fn an_unknown_mode_and_an_unknown_target_tag_are_refused() {
    let mut bytes = encode(&command()).unwrap();
    bytes[17] = 2;
    assert_eq!(decode(&bytes), Err(CommandError::UnknownMode));
    let mut bytes = encode(&command()).unwrap();
    bytes[18] = 4;
    assert_eq!(decode(&bytes), Err(CommandError::UnknownTag));
}

#[test]
fn a_bad_name_is_refused() {
    let mut bytes = word_bytes();
    // the module `event` starts at byte 23; an upper-case letter breaks the kebab rule
    bytes[23] = b'E';
    assert_eq!(decode(&bytes), Err(CommandError::BadName));
}

#[test]
fn a_bad_presence_byte_is_refused() {
    let mut bytes = encode(&command()).unwrap();
    let at = 19 + 4 + "calendars".len();
    assert_eq!(bytes[at], 1);
    bytes[at] = 2;
    assert_eq!(decode(&bytes), Err(CommandError::BadPresence));
    bytes[at] = 0;
    assert_eq!(decode(&bytes), Err(CommandError::BadPresence));
}

/// The two parameters `a` and `b` of `word_bytes` with their order or count changed on the wire.
fn with_params(params: &[(&str, &str)], count: u16) -> Vec<u8> {
    let mut bytes = word_bytes();
    bytes.truncate(bytes.len() - (2 + 4 + 1 + 4 + 1));
    bytes.extend_from_slice(&count.to_be_bytes());
    for (name, value) in params {
        for text in [name, value] {
            bytes.extend_from_slice(&u32::try_from(text.len()).unwrap().to_be_bytes());
            bytes.extend_from_slice(text.as_bytes());
        }
    }
    bytes
}

#[test]
fn unsorted_and_duplicate_params_on_the_wire_are_refused() {
    assert!(decode(&with_params(&[("a", "1"), ("b", "2")], 2)).is_ok());
    assert_eq!(
        decode(&with_params(&[("b", "2"), ("a", "1")], 2)),
        Err(CommandError::UnsortedParams)
    );
    assert_eq!(
        decode(&with_params(&[("a", "1"), ("a", "2")], 2)),
        Err(CommandError::DuplicateParam)
    );
}

#[test]
fn a_param_count_over_the_bound_and_a_long_value_are_refused() {
    assert_eq!(
        decode(&with_params(&[], 33)),
        Err(CommandError::TooManyParams)
    );
    let long = "x".repeat(1025);
    assert_eq!(
        decode(&with_params(&[("a", &long)], 1)),
        Err(CommandError::FieldTooLong)
    );
}

#[test]
fn a_value_that_is_not_utf8_is_refused() {
    let mut bytes = word_bytes();
    let last = bytes.len() - 1;
    bytes[last] = 0xff;
    assert_eq!(decode(&bytes), Err(CommandError::NotText));
}

#[test]
fn a_non_v7_object_id_is_refused() {
    let target = Target::Object {
        kind: fs_kernel_types::KindName::parse("Task").unwrap(),
        id: ID.parse().unwrap(),
    };
    let mut bytes = encode(&Command::new(Mode::Act, target, vec![]).unwrap()).unwrap();
    let at = bytes.len() - 2 - 16 + 6;
    bytes[at] = 0x4a;
    assert_eq!(decode(&bytes), Err(CommandError::BadObjectId));
}
