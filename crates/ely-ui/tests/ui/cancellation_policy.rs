//! 1802 CancellationPolicy: generated from compose; renders and answers its checks.

use ely_travel::{cancellation_policy};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cancellation_policy().deadlines(vec!["Until 1 March".into()]))))
}

#[test]
fn cancellation_policy_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/until 1 march/i").unwrap(), "missing {}; on screen: {:?}", "text:/until 1 march/i", app.screen().texts());
}
