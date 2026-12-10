//! 1469 ApprovalStatus: generated from compose; renders and answers its checks.

use ely_video::{approval_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(approval_status().stage(1).on_decide(move |k: &u32| said.set(format!("decide {k}").into())))))
}

#[test]
fn approval_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:APPROVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:decide 1").unwrap(), "missing {}; on screen: {:?}", "text:said:decide 1", app.screen().texts());
}
