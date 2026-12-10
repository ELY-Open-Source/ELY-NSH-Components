//! 0555 CreditScoreGauge: generated from compose; renders and answers its checks.

use ely_banking::{credit_score_gauge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(credit_score_gauge().score(752.0).history(vec![731.0, 752.0])))
}

#[test]
fn credit_score_gauge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:752").unwrap(), "missing {}; on screen: {:?}", "text:752", app.screen().texts());
}
