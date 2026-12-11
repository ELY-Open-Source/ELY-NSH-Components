//! 2470 TrafficFlowMap: generated from compose; renders and answers its checks.

use ely_gov::{traffic_flow_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(traffic_flow_map().points(vec![vec![1.0, 1.0]]).speeds(vec![18.0]).volumes(vec![900.0]).on_measure(move |i: &u32| said.set(format!("measure {i}").into())))))
}

#[test]
fn traffic_flow_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:VOLUME").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:measure 1").unwrap(), "missing {}; on screen: {:?}", "text:said:measure 1", app.screen().texts());
}
