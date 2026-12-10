//! 1923 MuteButton: generated from compose; renders and answers its checks.

use ely_social::{mute_button};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mute_button().level(0.4).on_change(move |v: &bool| said.set(format!("muted {v}").into())))))
}

#[test]
fn mute_button_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Mute microphone").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:muted true").unwrap(), "missing {}; on screen: {:?}", "text:said:muted true", app.screen().texts());
}
