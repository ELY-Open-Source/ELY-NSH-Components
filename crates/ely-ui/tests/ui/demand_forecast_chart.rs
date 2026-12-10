//! 0753 DemandForecastChart: generated from compose; renders and answers its checks.

use ely_logistics::{demand_forecast_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(demand_forecast_chart().ticks(vec!["W1".into(), "W2".into()]).actual(vec![40.0]).forecast(vec![38.0, 44.0]).values(vec!["8.2%".into(), "-1.4%".into(), "44".into()])))
}

#[test]
fn demand_forecast_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:8.2%").unwrap(), "missing {}; on screen: {:?}", "text:8.2%", app.screen().texts());
}
