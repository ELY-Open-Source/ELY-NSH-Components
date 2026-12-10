//! 1676 DefrostButtons: generated from compose; renders and answers its checks.

use ely_car::{defrost_buttons};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(defrost_buttons().on_change(move |e: &ely_car::DefrostButtonsEvent| { let ely_car::DefrostButtonsEvent::Change(i, on) = e; said.set(format!("key {i} {on}").into()) }))))
}

#[test]
fn defrost_buttons_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:REAR WINDOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 1 true").unwrap(), "missing {}; on screen: {:?}", "text:said:key 1 true", app.screen().texts());
}
