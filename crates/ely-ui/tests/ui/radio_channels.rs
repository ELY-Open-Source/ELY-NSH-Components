//! 2503 RadioChannels: generated from compose; renders and answers its checks.

use ely_gov::{radio_channels};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(radio_channels().channels(vec!["CH 1 Command".into(), "CH 2 Patrol".into()]).users(vec!["14 on".into(), "6 on".into()]).signal(4).on_change(move |i: &u32| said.set(format!("channel {i}").into())))))
}

#[test]
fn radio_channels_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^CH 2 Patrol$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:channel 1").unwrap(), "missing {}; on screen: {:?}", "text:said:channel 1", app.screen().texts());
}
