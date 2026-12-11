//! 2485 TrafficForecast: generated from compose; renders and answers its checks.

use ely_gov::{traffic_forecast};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(traffic_forecast().hours(vec!["16".into(), "17".into()]).counted(vec![1800.0]).forecast(vec![1800.0, 2600.0]).peak("17:30").on_horizon(move |i: &u32| said.set(format!("horizon {i}").into())))))
}

#[test]
fn traffic_forecast_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/17:30/i").unwrap(), "missing {}; on screen: {:?}", "text:/17:30/i", app.screen().texts());
    app.press("text:24 HOURS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:horizon 2").unwrap(), "missing {}; on screen: {:?}", "text:said:horizon 2", app.screen().texts());
}
