//! 0818 HealthSummaryCard: generated from compose; renders and answers its checks.

use ely_medical::{health_summary_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(health_summary_card().names(vec!["BP".into()]).values(vec!["118/76".into()]).trend(vec![71.0, 70.6])))
}

#[test]
fn health_summary_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:118/76").unwrap(), "missing {}; on screen: {:?}", "text:118/76", app.screen().texts());
}
