//! 0416 DrawdownChart: generated from compose; renders and answers its checks.

use ely_finance::{drawdown_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(drawdown_chart().equity(vec![100.0, 80.0, 90.0, 110.0])))
}

#[test]
fn drawdown_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Max drawdown -20.00 %").unwrap(), "missing {}; on screen: {:?}", "label:Max drawdown -20.00 %", app.screen().texts());
}
