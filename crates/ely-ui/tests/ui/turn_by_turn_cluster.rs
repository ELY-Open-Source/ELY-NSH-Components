//! 1630 TurnByTurnCluster: generated from compose; renders and answers its checks.

use ely_car::{turn_by_turn_cluster};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(turn_by_turn_cluster().street("Mill Lane").metres(250.0).from(800.0))))
}

#[test]
fn turn_by_turn_cluster_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/mill lane/i").unwrap(), "missing {}; on screen: {:?}", "text:/mill lane/i", app.screen().texts());
}
