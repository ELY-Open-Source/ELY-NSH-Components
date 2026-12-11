//! 2302 LoadForecast: generated from compose; renders and answers its checks.

use ely_energy::{load_forecast};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(load_forecast().peak("8420").hours(vec!["06".into(), "12".into()]).forecast(vec![6100.0, 8420.0]).actual(vec![6040.0]))))
}

#[test]
fn load_forecast_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:8420").unwrap(), "missing {}; on screen: {:?}", "text:8420", app.screen().texts());
}
