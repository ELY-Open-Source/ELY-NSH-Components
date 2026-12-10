//! 1148 CannedResponses: generated from compose; renders and answers its checks.

use ely_saas::{canned_responses};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(canned_responses().folders(vec!["Billing".into()]).titles(vec!["Refund issued".into()]).members(vec![0]).bodies(vec!["We refunded you.".into()]).on_insert(move |i: &u32| said.set(format!("insert {i}").into()))))
}

#[test]
fn canned_responses_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/refund issued/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:We refunded you.").unwrap(), "missing {}; on screen: {:?}", "text:We refunded you.", app.screen().texts());
    app.press("text:INSERT REPLY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:insert 0").unwrap(), "missing {}; on screen: {:?}", "text:said:insert 0", app.screen().texts());
}
