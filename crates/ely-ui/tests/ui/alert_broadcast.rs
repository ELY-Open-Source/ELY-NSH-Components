//! 2456 AlertBroadcast: generated from compose; renders and answers its checks.

use ely_gov::{alert_broadcast};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alert_broadcast().areas(vec!["Riverside".into()]))))
}

#[test]
fn alert_broadcast_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Riverside$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Riverside$/i", app.screen().texts());
    assert!(app.screen().matches("text:Select at least one area").unwrap(), "missing {}; on screen: {:?}", "text:Select at least one area", app.screen().texts());
    app.press("text:/^Riverside$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Enter alert message").unwrap(), "missing {}; on screen: {:?}", "text:Enter alert message", app.screen().texts());
}
