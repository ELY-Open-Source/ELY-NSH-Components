//! 2434 KpiTicker: generated from compose; renders and answers its checks.

use ely_gov::{kpi_ticker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(kpi_ticker().lines(vec!["AQI 42 -3".into(), "BUS 96% +1".into()]).on_change(move |i: &u32| said.set(format!("line {i}").into())))))
}

#[test]
fn kpi_ticker_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:City KPI ticker: AQI 42 -3").unwrap(), "missing {}; on screen: {:?}", "label:City KPI ticker: AQI 42 -3", app.screen().texts());
}
