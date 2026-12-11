//! 2346 HvacContainer: generated from compose; renders and answers its checks.

use ely_energy::{hvac_container};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hvac_container().running(false).readings(vec!["24.6 °C".into()]).on_run(move |b: &bool| said.set(format!("run {b}").into())))))
}

#[test]
fn hvac_container_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:24.6 °C").unwrap(), "missing {}; on screen: {:?}", "text:24.6 °C", app.screen().texts());
    app.press("label:Container HVAC").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run true").unwrap(), "missing {}; on screen: {:?}", "text:said:run true", app.screen().texts());
}
