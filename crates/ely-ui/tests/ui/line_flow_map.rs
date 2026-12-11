//! 2305 LineFlowMap: generated from compose; renders and answers its checks.

use ely_energy::{line_flow_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(line_flow_map().buses(vec!["A".into(), "B".into()]).flows(vec![vec![0.0, 1.0, 420.0]]).limits(vec![400.0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn line_flow_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Thermal overload Overloaded/i").unwrap(), "missing {}; on screen: {:?}", "label:/Thermal overload Overloaded/i", app.screen().texts());
    app.press("text:105%").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
