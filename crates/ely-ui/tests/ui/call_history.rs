//! 1934 CallHistory: generated from compose; renders and answers its checks.

use ely_social::{call_history};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(call_history().names(vec!["Mara".into()]).kinds(vec![2]).times(vec!["Tue".into()]).on_call(move |i: &u32| said.set(format!("call {i}").into())))))
}

#[test]
fn call_history_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Call back").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:call 0").unwrap(), "missing {}; on screen: {:?}", "text:said:call 0", app.screen().texts());
}
