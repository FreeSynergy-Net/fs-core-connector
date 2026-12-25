//! Round trip of the records answer: `RecordView` with its `kind`, `Page`, `Value`, `WriteResult`.

mod support;

use fs_core_contract::change_capnp::ChangeKind;
use fs_core_contract::records_capnp::{HiddenReason, page, record_view, value, write_result};
use support::{new_message, over_the_wire};

#[test]
fn a_record_view_keeps_every_field_and_its_kind() {
    let mut message = new_message();
    {
        let mut view = message.init_root::<record_view::Builder>();
        view.set_id("0192-task");
        view.set_revision("7");
        view.set_kind("Task");
        view.reborrow().init_may(1).set(0, "task.move");
        let mut hidden = view.reborrow().init_hidden(1);
        hidden.reborrow().get(0).set_path("owner.phone");
        hidden.reborrow().get(0).set_reason(HiddenReason::NoRight);
        let mut values = view.init_values(2);
        values.reborrow().get(0).set_path("title");
        values.reborrow().get(0).set_text("Plan");
        let mut map = values.reborrow().get(0).init_text_map(1);
        map.reborrow().get(0).set_lang("de");
        map.reborrow().get(0).set_text("Plan");
        values.reborrow().get(1).set_path("tags");
        values.get(1).set_text("a");
    }
    let reader = over_the_wire(&message);
    let view = reader.get_root::<record_view::Reader>().unwrap();
    assert_eq!(view.get_id().unwrap().to_str().unwrap(), "0192-task");
    assert_eq!(view.get_kind().unwrap().to_str().unwrap(), "Task");
    assert_eq!(view.get_revision().unwrap().to_str().unwrap(), "7");
    assert_eq!(
        view.get_may().unwrap().get(0).unwrap().to_str().unwrap(),
        "task.move"
    );
    let hidden = view.get_hidden().unwrap().get(0);
    assert_eq!(hidden.get_path().unwrap().to_str().unwrap(), "owner.phone");
    assert_eq!(hidden.get_reason().unwrap(), HiddenReason::NoRight);
    let values = view.get_values().unwrap();
    assert_eq!(values.len(), 2);
    let first: value::Reader = values.get(0);
    assert_eq!(first.get_path().unwrap().to_str().unwrap(), "title");
    assert_eq!(
        first
            .get_text_map()
            .unwrap()
            .get(0)
            .get_lang()
            .unwrap()
            .to_str()
            .unwrap(),
        "de"
    );
}

#[test]
fn a_row_without_a_kind_reads_as_empty() {
    // An old row: the writer never set `kind`.
    let mut message = new_message();
    {
        let mut view = message.init_root::<record_view::Builder>();
        view.set_id("0192-old");
        view.set_revision("1");
    }
    let reader = over_the_wire(&message);
    let view = reader.get_root::<record_view::Reader>().unwrap();
    assert_eq!(view.get_id().unwrap().to_str().unwrap(), "0192-old");
    assert!(
        view.get_kind().unwrap().is_empty(),
        "no kind means not named"
    );
}

#[test]
fn a_page_keeps_records_count_cursor_and_notice() {
    let mut message = new_message();
    {
        let mut page = message.init_root::<page::Builder>();
        page.reborrow().init_records(2).get(1).set_kind("Event");
        page.reborrow().init_count().set_estimated(120);
        page.reborrow().init_may(1).set(0, "event.create");
        page.reborrow().init_next().set_opaque(b"after-2");
        page.reborrow().init_notice().set_kind("not-set-up-yet");
    }
    let reader = over_the_wire(&message);
    let page = reader.get_root::<page::Reader>().unwrap();
    assert_eq!(page.get_records().unwrap().len(), 2);
    assert_eq!(
        page.get_records()
            .unwrap()
            .get(1)
            .get_kind()
            .unwrap()
            .to_str()
            .unwrap(),
        "Event"
    );
    assert!(matches!(
        page.get_count().which().unwrap(),
        page::count::Estimated(120)
    ));
    assert_eq!(page.get_next().unwrap().get_opaque().unwrap(), b"after-2");
    assert_eq!(
        page.get_notice()
            .unwrap()
            .get_kind()
            .unwrap()
            .to_str()
            .unwrap(),
        "not-set-up-yet"
    );
}

#[test]
fn a_page_without_a_count_says_unknown() {
    let mut message = new_message();
    message.init_root::<page::Builder>();
    let reader = over_the_wire(&message);
    let page = reader.get_root::<page::Reader>().unwrap();
    assert!(matches!(
        page.get_count().which().unwrap(),
        page::count::Unknown(())
    ));
    assert_eq!(page.get_next().unwrap().get_opaque().unwrap(), &[] as &[u8]);
}

#[test]
fn a_write_result_carries_the_change() {
    let mut message = new_message();
    {
        let mut result = message.init_root::<write_result::Builder>();
        result.set_record("0192-new");
        let mut change = result.init_change();
        change.set_kind(ChangeKind::Update);
        change.set_revision("8");
    }
    let reader = over_the_wire(&message);
    let result = reader.get_root::<write_result::Reader>().unwrap();
    assert_eq!(result.get_record().unwrap().to_str().unwrap(), "0192-new");
    assert!(result.get_text().unwrap().is_empty());
    let change = result.get_change().unwrap();
    assert_eq!(change.get_kind().unwrap(), ChangeKind::Update);
    assert_eq!(change.get_revision().unwrap().to_str().unwrap(), "8");
}
