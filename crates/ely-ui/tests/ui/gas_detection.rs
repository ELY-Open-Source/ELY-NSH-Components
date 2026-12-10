//! 2269 GasDetection: generated from compose; renders and answers its checks.

use ely_industry::{gas_detection};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gas_detection().area("Tank farm").gases(vec!["H2S".into()]).levels(vec![0.6]).readings(vec!["6 ppm".into()]))))
}

#[test]
fn gas_detection_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^6 ppm$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^6 ppm$/i", app.screen().texts());
    assert!(app.screen().matches("label:/Gas alarm Alarm/i").unwrap(), "missing {}; on screen: {:?}", "label:/Gas alarm Alarm/i", app.screen().texts());
}
