//! The names only the contract needs: profile name. One row per refusal; the generic names are tested in `fs-core-value`.

use fs_core_contract::names::{PROFILE_NAME_MAX, ProfileName};
use fs_core_value::CheckedName;

#[test]
fn a_kebab_word_is_a_profile_name_and_reads_as_written() {
    let name = ProfileName::parse("bot-seat").expect("a kebab word");
    assert_eq!(name.as_str(), "bot-seat");
    assert_eq!(name.to_string(), "bot-seat");
}

#[test]
fn what_is_not_a_kebab_word_is_refused() {
    let too_long = "a".repeat(PROFILE_NAME_MAX + 1);
    for bad in [
        "",
        "Bot",
        "bot_seat",
        "1bot",
        "-bot",
        "bot-",
        "bot--seat",
        "bot.seat",
        "bot seat",
        &too_long,
    ] {
        assert!(ProfileName::parse(bad).is_err(), "{bad:?} must be refused");
    }
}
