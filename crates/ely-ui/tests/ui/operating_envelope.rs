//! 2298 OperatingEnvelope: generated from compose; renders and answers its checks.

use ely_industry::{operating_envelope};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(operating_envelope().point(vec![0.5, 0.9]).limits(vec!["180–240 °C".into(), "18–26 bar".into()]))))
}

#[test]
fn operating_envelope_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Envelope status Outside limits/").unwrap(), "missing {}; on screen: {:?}", "label:/Envelope status Outside limits/", app.screen().texts());
    assert!(app.screen().matches("text:18–26 bar").unwrap(), "missing {}; on screen: {:?}", "text:18–26 bar", app.screen().texts());
}
