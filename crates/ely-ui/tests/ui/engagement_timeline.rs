//! 1041 EngagementTimeline: generated from compose; renders and answers its checks.

use ely_education::{engagement_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(engagement_timeline().milestones(vec!["Term starts".into(), "Mid-terms".into()]).dates(vec!["1 Sep".into(), "20 Oct".into()]).notes(vec!["Peak".into(), "Dip after".into()])))
}

#[test]
fn engagement_timeline_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:MID-TERMS").unwrap(), "missing {}; on screen: {:?}", "text:MID-TERMS", app.screen().texts());
    assert!(app.screen().matches("text:20 Oct").unwrap(), "missing {}; on screen: {:?}", "text:20 Oct", app.screen().texts());
}
