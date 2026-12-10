//! 1945 MuteOptions: generated from compose; renders and answers its checks.

use ely_social::{mute_options};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mute_options().name("Climbing club").on_mute(move |i: &u32| said.set(format!("mute {i}").into())))))
}

#[test]
fn mute_options_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:1 WEEK").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE MUTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mute 1").unwrap(), "missing {}; on screen: {:?}", "text:said:mute 1", app.screen().texts());
}
