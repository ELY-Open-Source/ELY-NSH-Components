//! 1334 CountInToggle: generated from compose; renders and answers its checks.

use ely_audio::{count_in_toggle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(count_in_toggle().bars(vec!["1".into(), "2".into()]).beat(9).on_toggle(move |v: &bool| said.set(format!("count {v}").into())))))
}

#[test]
fn count_in_toggle_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Count-in").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:count true").unwrap(), "missing {}; on screen: {:?}", "text:said:count true", app.screen().texts());
}
