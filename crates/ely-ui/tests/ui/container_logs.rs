//! 1241 ContainerLogs: generated from compose; renders and answers its checks.

use ely_devtools::{container_logs};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(container_logs().containers(vec!["app".into(), "proxy".into()]).owners(vec![0, 1]).lines(vec!["INFO: app ready".into(), "WARN: proxy slow".into()]))))
}

#[test]
fn container_logs_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/app ready/").unwrap(), "missing {}; on screen: {:?}", "text:/app ready/", app.screen().texts());
    assert!(!app.screen().matches("text:/proxy slow/").unwrap(), "still shows {}; on screen: {:?}", "text:/proxy slow/", app.screen().texts());
}
