//! 1588 AutomationLog: generated from compose; renders and answers its checks.

use ely_home::{automation_log};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(automation_log().lines(vec!["INFO: Porch light on".into()]))))
}

#[test]
fn automation_log_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/porch light on/i").unwrap(), "missing {}; on screen: {:?}", "text:/porch light on/i", app.screen().texts());
}
