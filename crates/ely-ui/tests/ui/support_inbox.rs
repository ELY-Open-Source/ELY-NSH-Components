//! 1145 SupportInbox: generated from compose; renders and answers its checks.

use ely_saas::{support_inbox};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(support_inbox().subjects(vec!["Cannot log in".into(), "Refund".into()]).requesters(vec!["Ana".into(), "Ben".into()]).statuses(vec![0, 1]).priorities(vec![3, 1]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn support_inbox_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PENDING").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:REFUND").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
