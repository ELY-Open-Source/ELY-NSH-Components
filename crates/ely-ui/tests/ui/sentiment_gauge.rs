//! 0435 SentimentGauge: generated from compose; renders and answers its checks.

use ely_finance::{sentiment_gauge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sentiment_gauge().value(72.0).history(vec![50.0, 60.0, 72.0])))
}

#[test]
fn sentiment_gauge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Market sentiment 72.0 pts").unwrap(), "missing {}; on screen: {:?}", "label:Market sentiment 72.0 pts", app.screen().texts());
    assert!(app.screen().matches("text:Greed").unwrap(), "missing {}; on screen: {:?}", "text:Greed", app.screen().texts());
}
