//! 2368 ForecastErrorChart: generated from compose; renders and answers its checks.

use ely_energy::{forecast_error_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(forecast_error_chart().scores(vec!["14.2 MW".into()]))))
}

#[test]
fn forecast_error_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:14.2 MW").unwrap(), "missing {}; on screen: {:?}", "text:14.2 MW", app.screen().texts());
}
