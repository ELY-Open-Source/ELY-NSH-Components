//! 1357 ChorusPanel: generated from compose; renders and answers its checks.

use ely_audio::{chorus_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chorus_panel().motion(vec![0.8, 0.4]).mix(0.5).on_voices(move |i: &u32| said.set(format!("voices {i}").into())))))
}

#[test]
fn chorus_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:3").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:voices 1").unwrap(), "missing {}; on screen: {:?}", "text:said:voices 1", app.screen().texts());
}
