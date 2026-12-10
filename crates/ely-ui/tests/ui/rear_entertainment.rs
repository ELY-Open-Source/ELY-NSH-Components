//! 1661 RearEntertainment: generated from compose; renders and answers its checks.

use ely_car::{rear_entertainment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rear_entertainment().titles(vec!["Ocean".into()]).on_play(move |i: &u32| said.set(format!("play {i}").into())))))
}

#[test]
fn rear_entertainment_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PLAY NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:play 0").unwrap(), "missing {}; on screen: {:?}", "text:said:play 0", app.screen().texts());
}
