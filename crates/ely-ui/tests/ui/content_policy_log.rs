//! 2628 ContentPolicyLog: generated from compose; renders and answers its checks.

use ely_ai::{content_policy_log};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(content_policy_log().filters(vec!["Blocked".into()]).rows(vec![vec!["09:12".into(), "Self-harm".into(), "Blocked".into(), "...".into()]]).on_clear(move || said.set("clear".into())))))
}

#[test]
fn content_policy_log_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:09:12").unwrap(), "missing {}; on screen: {:?}", "text:09:12", app.screen().texts());
    app.press("text:CLEAR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:clear").unwrap(), "missing {}; on screen: {:?}", "text:said:clear", app.screen().texts());
}
