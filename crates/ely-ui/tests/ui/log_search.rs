//! 1199 LogSearch: generated from compose; renders and answers its checks.

use ely_devtools::{log_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(log_search().services(vec!["api".into()]).sources(vec![0, 0]).times(vec!["10:00".into(), "10:01".into()]).levels(vec![0, 2]).messages(vec!["started".into(), "timeout".into()]).on_open(move |i: &u32| said.set(format!("line {i}").into())))))
}

#[test]
fn log_search_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:timeout").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:line 1").unwrap(), "missing {}; on screen: {:?}", "text:said:line 1", app.screen().texts());
}
