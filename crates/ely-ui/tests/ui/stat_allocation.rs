//! 2118 StatAllocation: generated from compose; renders and answers its checks.

use ely_game::{stat_allocation};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(stat_allocation().base(vec![5, 5, 5, 5, 5, 5]).points(3).on_confirm(move |v: &Vec<u32>| said.set(format!("set {v:?}").into())))))
}

#[test]
fn stat_allocation_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/^Increase STR$/").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CONFIRM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:set [6, 5, 5, 5, 5, 5]").unwrap(), "missing {}; on screen: {:?}", "text:said:set [6, 5, 5, 5, 5, 5]", app.screen().texts());
}
