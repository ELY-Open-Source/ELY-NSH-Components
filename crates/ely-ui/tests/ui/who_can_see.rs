//! 1939 WhoCanSee: generated from compose; renders and answers its checks.

use ely_social::{who_can_see};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(who_can_see().on_change(move |i: &u32| said.set(format!("audience {i}").into())))))
}

#[test]
fn who_can_see_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ONLY ME").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:audience 3").unwrap(), "missing {}; on screen: {:?}", "text:said:audience 3", app.screen().texts());
}
