//! 2331 DegradationTrend: generated from compose; renders and answers its checks.

use ely_energy::{degradation_trend};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(degradation_trend().rate(-0.62).years(vec!["2024".into()]).measured(vec![96.0]).warranty(vec![97.0]))))
}

#[test]
fn degradation_trend_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Below warranty floor$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Below warranty floor$/i", app.screen().texts());
}
