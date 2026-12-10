//! 0434 YieldCurveChart: generated from compose; renders and answers its checks.

use ely_finance::{yield_curve_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(yield_curve_chart().maturities(vec!["3M".into(), "2Y".into(), "10Y".into()]).curves(vec![vec![5.3, 4.8, 4.3]])))
}

#[test]
fn yield_curve_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:-50").unwrap(), "missing {}; on screen: {:?}", "text:-50", app.screen().texts());
}
