//! 2264 AlarmPriorityBadge: generated from compose; renders and answers its checks.

use ely_industry::{alarm_priority_badge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_priority_badge().priority(1).count(4).lit(true))))
}

#[test]
fn alarm_priority_badge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Respond within 10 minutes.").unwrap(), "missing {}; on screen: {:?}", "text:Respond within 10 minutes.", app.screen().texts());
    assert!(app.screen().matches("label:/High Unacknowledged/").unwrap(), "missing {}; on screen: {:?}", "label:/High Unacknowledged/", app.screen().texts());
}
