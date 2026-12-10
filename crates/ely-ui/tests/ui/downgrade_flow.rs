//! 1106 DowngradeFlow: generated from compose; renders and answers its checks.

use ely_saas::{downgrade_flow};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(downgrade_flow().plans(vec!["Free".into()]).losses(vec!["SSO".into()]).ends("1 Jan"))))
}

#[test]
fn downgrade_flow_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:FREE").unwrap(), "missing {}; on screen: {:?}", "text:FREE", app.screen().texts());
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:SSO").unwrap(), "missing {}; on screen: {:?}", "text:SSO", app.screen().texts());
}
