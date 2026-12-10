//! 0579 SecurityCenter: generated from compose; renders and answers its checks.

use ely_banking::{security_center};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(security_center().passed(vec![0, 1, 2]).on_fix(move |i: &u32| said.set(format!("fix {i}").into())))))
}

#[test]
fn security_center_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ENABLE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:fix 3").unwrap(), "missing {}; on screen: {:?}", "text:said:fix 3", app.screen().texts());
}
