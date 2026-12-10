//! 2001 SleepTimerAudio: generated from compose; renders and answers its checks.

use ely_media::{sleep_timer_audio};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sleep_timer_audio().on_set(move |i: &u32| said.set(format!("set {i}").into())))))
}

#[test]
fn sleep_timer_audio_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:30 MIN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:set 2").unwrap(), "missing {}; on screen: {:?}", "text:said:set 2", app.screen().texts());
}
