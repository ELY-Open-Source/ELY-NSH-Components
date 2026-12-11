//! 2308 SwitchingOrder: generated from compose; renders and answers its checks.

use ely_energy::{switching_order};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(switching_order().number("SO-118").steps(vec!["Open Q12".into(), "Earth L4".into()]).current(0))))
}

#[test]
fn switching_order_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Open Q12$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Open Q12$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^Earth L4$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Earth L4$/i", app.screen().texts());
}
