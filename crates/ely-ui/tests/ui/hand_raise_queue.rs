//! 1933 HandRaiseQueue: generated from compose; renders and answers its checks.

use ely_social::{hand_raise_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hand_raise_queue().names(vec!["Ola".into()]).waits(vec!["1 min".into()]).on_invite(move |i: &u32| said.set(format!("invite {i}").into())))))
}

#[test]
fn hand_raise_queue_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:INVITE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:invite 0").unwrap(), "missing {}; on screen: {:?}", "text:said:invite 0", app.screen().texts());
}
