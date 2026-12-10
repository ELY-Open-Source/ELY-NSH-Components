//! 1366 BypassToggle: generated from compose; renders and answers its checks.

use ely_audio::{bypass_toggle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(bypass_toggle().name("Reverb").checked(true).on_change(move |v: &bool| said.set(format!("in {v}").into()))))
}

#[test]
fn bypass_toggle_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Active Engaged").unwrap(), "missing {}; on screen: {:?}", "label:Active Engaged", app.screen().texts());
    app.press("label:Reverb").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:in false").unwrap(), "missing {}; on screen: {:?}", "text:said:in false", app.screen().texts());
}
