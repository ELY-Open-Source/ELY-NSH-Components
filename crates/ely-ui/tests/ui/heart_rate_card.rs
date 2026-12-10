//! 0912 HeartRateCard: generated from compose; renders and answers its checks.

use ely_medical::{heart_rate_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(heart_rate_card().bpm(72.0).resting(60.0).recent(vec![64.0, 70.0, 72.0])))
}

#[test]
fn heart_rate_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:+12").unwrap(), "missing {}; on screen: {:?}", "text:+12", app.screen().texts());
}
