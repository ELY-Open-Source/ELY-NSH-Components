//! 1200 LogStream: generated from compose; renders and answers its checks.

use ely_devtools::{log_stream};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(log_stream().services(vec!["api".into(), "web".into()]).sources(vec![0, 1]).lines(vec!["INFO: up".into(), "WARN: slow".into()]).live(true))))
}

#[test]
fn log_stream_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:WEB").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:/up$/").unwrap(), "still shows {}; on screen: {:?}", "text:/up$/", app.screen().texts());
}
