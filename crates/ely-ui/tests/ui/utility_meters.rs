//! 2286 UtilityMeters: generated from compose; renders and answers its checks.

use ely_industry::{utility_meters};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(utility_meters().rows(vec![vec!["EM-01 Main".into(), "184220".into(), "191870".into(), "7650 kWh".into()]]).total("7650 kWh"))))
}

#[test]
fn utility_meters_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^EM\\-01 Main$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^EM\\-01 Main$/i", app.screen().texts());
    assert!(app.screen().matches("text:/7650 kWh/i >> nth=1").unwrap(), "missing {}; on screen: {:?}", "text:/7650 kWh/i >> nth=1", app.screen().texts());
}
