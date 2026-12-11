//! 2329 GenerationForecast: generated from compose; renders and answers its checks.

use ely_energy::{generation_forecast};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(generation_forecast().on_horizon(move |i: &u32| said.set(format!("horizon {i}").into())))))
}

#[test]
fn generation_forecast_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:24h").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:horizon 1").unwrap(), "missing {}; on screen: {:?}", "text:said:horizon 1", app.screen().texts());
}
