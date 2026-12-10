//! 1111 UsageMeter: generated from compose; renders and answers its checks.

use ely_saas::{usage_meter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(usage_meter().label("API calls").used(120000.0).included(100000.0).unit("calls").rate(0.001).currency("USD")))
}

#[test]
fn usage_meter_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/20\\.00 USD/").unwrap(), "missing {}; on screen: {:?}", "text:/20\\.00 USD/", app.screen().texts());
}
