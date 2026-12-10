//! 2093 SaveSlots: generated from compose; renders and answers its checks.

use ely_game::{save_slots};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(save_slots().shots(vec!["a.png".into(), "".into()]).places(vec!["Dock".into()]).on_new(move |i: &u32| said.set(format!("new {i}").into())))))
}

#[test]
fn save_slots_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NEW SAVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:new 1").unwrap(), "missing {}; on screen: {:?}", "text:said:new 1", app.screen().texts());
}
