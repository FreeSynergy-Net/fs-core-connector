//! Round trip of the door stamp, the instance socket words and the common shapes.

mod support;

use fs_core_contract::common_capnp::problem;
use fs_core_contract::instance_capnp::instance;
use fs_core_contract::stamp_capnp::{Acting, stamp};
use support::{new_message, over_the_wire};

#[test]
fn a_stamp_keeps_every_field() {
    let mut message = new_message();
    {
        let mut stamp = message.init_root::<stamp::Builder>();
        stamp.set_version(2);
        stamp.set_caller("person:kal");
        stamp.set_acting(Acting::Ai);
        stamp.set_seat("ai-seat");
        stamp.set_delegated("person:ori");
        stamp.set_principal("person:ori");
        stamp.set_word("member-add");
        stamp.set_program_package("fs-calendars");
        stamp.set_program_version("1.2.3");
        stamp.set_home("/home/kal");
        stamp.set_audience("fs-core-objects");
        stamp.reborrow().init_connection().set_lo(77);
        let mut peer = stamp.reborrow().init_peer();
        peer.set_uid(1000);
        peer.set_pid(4242);
        peer.set_pid_start_ticks(99);
        stamp.set_boot_id("boot-5");
        stamp.set_issued(1_000);
        stamp.set_expiry(301_000);
        stamp.set_rights_epoch(12);
        stamp.set_nonce(&[1; 16]);
        stamp.set_protected(&[7; 64]);
    }
    let reader = over_the_wire(&message);
    let stamp = reader.get_root::<stamp::Reader>().unwrap();
    assert_eq!(stamp.get_version(), 2);
    assert_eq!(stamp.get_caller().unwrap().to_str().unwrap(), "person:kal");
    assert_eq!(stamp.get_acting().unwrap(), Acting::Ai);
    assert_eq!(
        stamp.get_delegated().unwrap().to_str().unwrap(),
        "person:ori"
    );
    assert_eq!(
        stamp.get_principal().unwrap().to_str().unwrap(),
        "person:ori"
    );
    assert_eq!(stamp.get_word().unwrap().to_str().unwrap(), "member-add");
    assert_eq!(
        stamp.get_program_package().unwrap().to_str().unwrap(),
        "fs-calendars"
    );
    assert_eq!(
        stamp.get_program_version().unwrap().to_str().unwrap(),
        "1.2.3"
    );
    assert_eq!(stamp.get_home().unwrap().to_str().unwrap(), "/home/kal");
    assert_eq!(
        stamp.get_audience().unwrap().to_str().unwrap(),
        "fs-core-objects"
    );
    assert_eq!(stamp.get_connection().unwrap().get_lo(), 77);
    assert_eq!(stamp.get_peer().unwrap().get_pid(), 4242);
    assert_eq!(stamp.get_peer().unwrap().get_pid_start_ticks(), 99);
    assert_eq!(stamp.get_boot_id().unwrap().to_str().unwrap(), "boot-5");
    assert_eq!(stamp.get_expiry(), 301_000);
    assert_eq!(stamp.get_rights_epoch(), 12);
    assert_eq!(stamp.get_nonce().unwrap(), &[1; 16]);
    assert_eq!(stamp.get_protected().unwrap().len(), 64);
}

#[test]
fn an_empty_stamp_acts_as_a_person_for_nobody() {
    let mut message = new_message();
    message.init_root::<stamp::Builder>();
    let reader = over_the_wire(&message);
    let stamp = reader.get_root::<stamp::Reader>().unwrap();
    assert_eq!(stamp.get_acting().unwrap(), Acting::Person);
    assert!(stamp.get_delegated().unwrap().is_empty());
    // no word and no program: empty texts
    assert!(stamp.get_word().unwrap().is_empty());
    assert!(stamp.get_program_package().unwrap().is_empty());
    assert!(stamp.get_program_version().unwrap().is_empty());
}

#[test]
fn the_instance_socket_hands_words_to_the_running_window() {
    let mut message = new_message();
    {
        let params = message.init_root::<instance::open_params::Builder>();
        let mut words = params.init_words(2);
        words.set(0, "open");
        words.set(1, "board-1");
    }
    let reader = over_the_wire(&message);
    let params = reader.get_root::<instance::open_params::Reader>().unwrap();
    let words = params.get_words().unwrap();
    assert_eq!(words.len(), 2);
    assert_eq!(words.get(1).unwrap().to_str().unwrap(), "board-1");
    let mut message = new_message();
    message
        .init_root::<instance::open_results::Builder>()
        .set_accepted(true);
    let reader = over_the_wire(&message);
    assert!(
        reader
            .get_root::<instance::open_results::Reader>()
            .unwrap()
            .get_accepted()
    );
}

#[test]
fn a_problem_keeps_its_extensions() {
    let mut message = new_message();
    {
        let mut problem = message.init_root::<problem::Builder>();
        problem.set_status(404);
        let mut extensions = problem.init_extensions(1);
        extensions.reborrow().get(0).set_key("issue");
        extensions.reborrow().get(0).set_value("unknown-form");
    }
    let reader = over_the_wire(&message);
    let problem = reader.get_root::<problem::Reader>().unwrap();
    assert_eq!(problem.get_status(), 404);
    assert_eq!(
        problem
            .get_extensions()
            .unwrap()
            .get(0)
            .get_value()
            .unwrap()
            .to_str()
            .unwrap(),
        "unknown-form"
    );
}
