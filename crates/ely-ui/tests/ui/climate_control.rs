//! 1672 ClimateControl: generated from compose; renders and answers its checks.

use ely_car::{climate_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(climate_control().temps(vec![21.0, 22.5]).on_airflow(move |i: &u32| said.set(format!("air {i}").into())))))
}

#[test]
fn climate_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SCREEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:air 2").unwrap(), "missing {}; on screen: {:?}", "text:said:air 2", app.screen().texts());
}
