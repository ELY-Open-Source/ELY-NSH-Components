//! 2457 RiskZoneLayer: generated from compose; renders and answers its checks.

use ely_gov::{risk_zone_layer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(risk_zone_layer().zones(vec!["Low bank".into(), "Hill slope".into()]).levels(vec![3, 0]).kinds(vec!["Flood".into(), "Landslide".into()]).people(vec![1200.0, 300.0]).on_select(move |i: &u32| said.set(format!("zone {i}").into())))))
}

#[test]
fn risk_zone_layer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Hill slope$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Hill slope$/i", app.screen().texts());
    app.press("text:EXTREME >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:/^Hill slope$/i").unwrap(), "still shows {}; on screen: {:?}", "text:/^Hill slope$/i", app.screen().texts());
    app.press("text:/^Low bank$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:zone 0").unwrap(), "missing {}; on screen: {:?}", "text:said:zone 0", app.screen().texts());
}
