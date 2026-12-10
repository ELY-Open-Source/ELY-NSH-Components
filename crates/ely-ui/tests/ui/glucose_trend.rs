//! 0916 GlucoseTrend: generated from compose; renders and answers its checks.

use ely_medical::{glucose_trend};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(glucose_trend().times(vec!["08:00".into(), "12:00".into()]).values(vec![5.4, 11.2]).low(3.9).high(10.0)))
}

#[test]
fn glucose_trend_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:In target range Out of range").unwrap(), "missing {}; on screen: {:?}", "label:In target range Out of range", app.screen().texts());
}
