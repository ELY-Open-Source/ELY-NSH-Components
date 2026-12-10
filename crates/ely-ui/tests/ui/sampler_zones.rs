//! 1322 SamplerZones: generated from compose; renders and answers its checks.

use ely_audio::{sampler_zones};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sampler_zones().samples(vec!["Piano C3".into(), "Piano C4".into()]).lows(vec![48, 60]).highs(vec![59, 71]).roots(vec![48, 60]).on_select(move |i: &u32| said.set(format!("zone {i}").into())))))
}

#[test]
fn sampler_zones_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:C4–B4").unwrap(), "missing {}; on screen: {:?}", "text:C4–B4", app.screen().texts());
    app.press("text:/piano c4/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:zone 1").unwrap(), "missing {}; on screen: {:?}", "text:said:zone 1", app.screen().texts());
}
