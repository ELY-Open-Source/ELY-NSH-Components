//! 1745 SplitFare: generated from compose; renders and answers its checks.

use ely_travel::{split_fare};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(split_fare().riders(vec!["Me".into(), "Ana".into()]).fare(20.0).on_send(move |v: &Vec<String>| said.set(format!("send {}", v.len()).into())))))
}

#[test]
fn split_fare_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SEND SPLIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send 2").unwrap(), "missing {}; on screen: {:?}", "text:said:send 2", app.screen().texts());
}
