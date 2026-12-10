//! 1239 PodTable: generated from compose; renders and answers its checks.

use ely_devtools::{pod_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(pod_table().namespaces(vec!["default".into(), "kube-system".into()]).owners(vec![0, 1]).pods(vec!["web-7f".into(), "dns-2c".into()]).phases(vec![0, 0]).restarts(vec![0, 3]).ages(vec!["2d".into(), "9d".into()]))))
}

#[test]
fn pod_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.screen().matches("text:dns-2c").unwrap(), "still shows {}; on screen: {:?}", "text:dns-2c", app.screen().texts());
    app.press("text:KUBE-SYSTEM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:dns-2c").unwrap(), "missing {}; on screen: {:?}", "text:dns-2c", app.screen().texts());
}
