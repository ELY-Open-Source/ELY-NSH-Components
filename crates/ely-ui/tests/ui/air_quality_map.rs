//! 2443 AirQualityMap: generated from compose; renders and answers its checks.

use ely_gov::{air_quality_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(air_quality_map().stations(vec!["Port".into()]).points(vec![vec![1.0, 1.0]]).readings(vec![62.0]).on_pollutant(move |i: &u32| said.set(format!("pollutant {i}").into())))))
}

#[test]
fn air_quality_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Port$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Port$/i", app.screen().texts());
    app.press("text:PM2.5").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pollutant 1").unwrap(), "missing {}; on screen: {:?}", "text:said:pollutant 1", app.screen().texts());
}
