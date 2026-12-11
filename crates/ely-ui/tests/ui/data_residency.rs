//! 2633 DataResidency: generated from compose; renders and answers its checks.

use ely_ai::{data_residency};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(data_residency().regions(vec!["EU".into(), "US".into()]).latencies(vec!["40 ms".into(), "90 ms".into()]).facts(vec!["Frankfurt".into(), "Frankfurt".into(), "Dublin".into()]).on_change(move |i: &u32| said.set(format!("region {i}").into())))))
}

#[test]
fn data_residency_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Dublin").unwrap(), "missing {}; on screen: {:?}", "text:Dublin", app.screen().texts());
    app.press("text:US").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:region 1").unwrap(), "missing {}; on screen: {:?}", "text:said:region 1", app.screen().texts());
}
