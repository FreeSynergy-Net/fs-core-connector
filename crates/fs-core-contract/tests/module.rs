//! Round trip of the words that carry options and answers: `invoke`, `revert`, `page`, `changes`.

mod support;

use fs_core_contract::change_capnp::{ChangeKind, change_ref, conflict};
use fs_core_contract::common_capnp::{condition_spec, problem};
use fs_core_contract::module_capnp::{invoke_answer, module};
use support::{new_message, over_the_wire};

#[test]
fn invoke_carries_its_options_in_one_struct() {
    let mut message = new_message();
    {
        let mut params = message.init_root::<module::invoke_params::Builder>();
        params.set_command("card.move");
        params.set_record("0192-card");
        params.reborrow().init_args(1).get(0).set_path("lane");
        let mut options = params.init_options();
        options.set_expect("7");
        options.set_kind("Card");
        options.set_activity("Move");
        options.reborrow().init_step().set_run("run-1");
        options
            .reborrow()
            .init_trail(2)
            .get(1)
            .set_workflow("board.sort");
    }
    let reader = over_the_wire(&message);
    let params = reader.get_root::<module::invoke_params::Reader>().unwrap();
    assert_eq!(params.get_command().unwrap().to_str().unwrap(), "card.move");
    assert_eq!(
        params
            .get_args()
            .unwrap()
            .get(0)
            .get_path()
            .unwrap()
            .to_str()
            .unwrap(),
        "lane"
    );
    let options = params.get_options().unwrap();
    assert_eq!(options.get_expect().unwrap().to_str().unwrap(), "7");
    assert_eq!(options.get_kind().unwrap().to_str().unwrap(), "Card");
    assert_eq!(options.get_activity().unwrap().to_str().unwrap(), "Move");
    assert_eq!(
        options
            .get_step()
            .unwrap()
            .get_run()
            .unwrap()
            .to_str()
            .unwrap(),
        "run-1"
    );
    let trail = options.get_trail().unwrap();
    assert_eq!(trail.len(), 2);
    assert_eq!(
        trail.get(1).get_workflow().unwrap().to_str().unwrap(),
        "board.sort"
    );
}

#[test]
fn a_refused_invoke_answers_with_problem_and_conflict() {
    let mut message = new_message();
    {
        let mut answer = message.init_root::<invoke_answer::Builder>();
        answer.set_failed(true);
        let mut problem = answer.reborrow().init_problem();
        problem.set_type("module-conflict");
        problem.set_status(409);
        let mut conflict = answer.init_conflict();
        conflict.reborrow().init_by().set_object("0192-card");
        let mut fields = conflict.init_fields(1);
        fields.reborrow().get(0).set_path("lane");
        fields.reborrow().get(0).set_current("done");
        fields.reborrow().get(0).set_mine("doing");
    }
    let reader = over_the_wire(&message);
    let answer = reader.get_root::<invoke_answer::Reader>().unwrap();
    assert!(answer.get_failed());
    let problem: problem::Reader = answer.get_problem().unwrap();
    assert_eq!(problem.get_status(), 409);
    assert_eq!(
        problem.get_type().unwrap().to_str().unwrap(),
        "module-conflict"
    );
    let conflict: conflict::Reader = answer.get_conflict().unwrap();
    assert_eq!(
        conflict
            .get_by()
            .unwrap()
            .get_object()
            .unwrap()
            .to_str()
            .unwrap(),
        "0192-card"
    );
    let clash = conflict.get_fields().unwrap().get(0);
    assert_eq!(clash.get_current().unwrap().to_str().unwrap(), "done");
    assert_eq!(clash.get_mine().unwrap().to_str().unwrap(), "doing");
}

#[test]
fn a_change_reference_round_trips() {
    let mut message = new_message();
    {
        let mut change = message.init_root::<change_ref::Builder>();
        change.reborrow().init_activity().set_lo(42);
        change.set_object("0192-card");
        change.set_revision("8");
        change.set_before("7");
        change.set_kind(ChangeKind::Undo);
        change
            .reborrow()
            .init_at()
            .set_unix_millis(1_700_000_000_000);
        change.reborrow().init_undoes().set_hi(9);
        change.init_origin().set_program("fs-tasks");
    }
    let reader = over_the_wire(&message);
    let change = reader.get_root::<change_ref::Reader>().unwrap();
    assert_eq!(change.get_activity().unwrap().get_lo(), 42);
    assert_eq!(change.get_kind().unwrap(), ChangeKind::Undo);
    assert_eq!(
        change.get_at().unwrap().get_unix_millis(),
        1_700_000_000_000
    );
    assert_eq!(change.get_undoes().unwrap().get_hi(), 9);
    assert_eq!(change.get_before().unwrap().to_str().unwrap(), "7");
    assert_eq!(
        change
            .get_origin()
            .unwrap()
            .get_program()
            .unwrap()
            .to_str()
            .unwrap(),
        "fs-tasks"
    );
}

#[test]
fn page_params_carry_a_nested_condition() {
    let mut message = new_message();
    {
        let mut params = message.init_root::<module::page_params::Builder>();
        params.set_form("cards-in-columns@1.4.0");
        params.set_limit(50);
        let mut condition = params.init_where();
        condition.set_kind("all");
        let mut parts = condition.init_parts(1);
        parts.reborrow().get(0).set_kind("field-is");
        parts.reborrow().get(0).init_args(1).get(0).set_text("open");
    }
    let reader = over_the_wire(&message);
    let params = reader.get_root::<module::page_params::Reader>().unwrap();
    assert_eq!(params.get_limit(), 50);
    let condition: condition_spec::Reader = params.get_where().unwrap();
    assert_eq!(condition.get_kind().unwrap().to_str().unwrap(), "all");
    let leaf = condition.get_parts().unwrap().get(0);
    assert_eq!(
        leaf.get_args()
            .unwrap()
            .get(0)
            .get_text()
            .unwrap()
            .to_str()
            .unwrap(),
        "open"
    );
}

#[test]
fn the_other_words_have_their_arguments() {
    let mut message = new_message();
    {
        let mut params = message.init_root::<module::changes_params::Builder>();
        params.set_scope("board-1");
        params.set_run("run-1");
        params.set_limit(20);
    }
    let reader = over_the_wire(&message);
    let params = reader.get_root::<module::changes_params::Reader>().unwrap();
    assert_eq!(params.get_run().unwrap().to_str().unwrap(), "run-1");
    let mut message = new_message();
    {
        let mut params = message.init_root::<module::introduce_params::Builder>();
        params.set_program("fs-tasks");
        params.set_device("device-key");
    }
    let reader = over_the_wire(&message);
    let params = reader
        .get_root::<module::introduce_params::Reader>()
        .unwrap();
    assert_eq!(params.get_program().unwrap().to_str().unwrap(), "fs-tasks");
    assert!(params.get_instance().unwrap().is_empty());
}
