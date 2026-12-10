//! 1707 Supercharge: generated from compose; renders and answers its checks.

use ely_car::{supercharge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(supercharge().charge(46.0).power("212").figures(vec!["31 kWh".into(), "£14.20".into()]))))
}

#[test]
fn supercharge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/31 kWh/i").unwrap(), "missing {}; on screen: {:?}", "text:/31 kWh/i", app.screen().texts());
}
