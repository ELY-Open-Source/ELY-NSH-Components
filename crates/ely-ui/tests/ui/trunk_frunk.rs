//! 1680 TrunkFrunk: generated from compose; renders and answers its checks.

use ely_car::{trunk_frunk};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trunk_frunk().open(vec![1]))))
}

#[test]
fn trunk_frunk_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Rear boot/i").unwrap(), "missing {}; on screen: {:?}", "label:/Rear boot/i", app.screen().texts());
}
