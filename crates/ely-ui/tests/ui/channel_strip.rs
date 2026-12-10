//! 1293 ChannelStrip: generated from compose; renders and answers its checks.

use ely_audio::{channel_strip};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(channel_strip().name("Bass").level(-6.0).peak(-10.0).on_solo(move |v: &bool| said.set(format!("solo {v}").into())))))
}

#[test]
fn channel_strip_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SOLO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:solo true").unwrap(), "missing {}; on screen: {:?}", "text:said:solo true", app.screen().texts());
}
