//! 0567 PreApprovalBadge: generated from compose; renders and answers its checks.

use ely_banking::{pre_approval_badge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pre_approval_badge().amount("$350,000").expires(0.0)))
}

#[test]
fn pre_approval_badge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PRE-APPROVED").unwrap(), "missing {}; on screen: {:?}", "text:PRE-APPROVED", app.screen().texts());
    assert!(app.screen().matches("text:$350,000").unwrap(), "missing {}; on screen: {:?}", "text:$350,000", app.screen().texts());
}
