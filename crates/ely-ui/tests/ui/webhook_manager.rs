//! 1128 WebhookManager: generated from compose; renders and answers its checks.

use ely_saas::{webhook_manager};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(webhook_manager().urls(vec!["https://a.io/hook".into()]).events(vec![vec!["invoice.paid".into()]]).states(vec![1]).kinds(vec!["invoice.paid".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn webhook_manager_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:https://a.io/hook").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
