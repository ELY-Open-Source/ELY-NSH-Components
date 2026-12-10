//! 0370 IndicatorPanel: generated from compose; renders and answers its checks.

use ely_finance::{indicator_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(indicator_panel().studies(vec![vec![40.0, 55.0, 62.0]]).period(14.0).on_period(move |v: &f32| said.set(format!("period {v}").into()))))
}

#[test]
fn indicator_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = nsh_core::platform::Os::MacOs).unwrap();
    assert!(app.screen().matches("label:Lookback period").unwrap(), "missing {}; on screen: {:?}", "label:Lookback period", app.screen().texts());
    app.press_key("tab").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("tab").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("right").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:period 15").unwrap(), "missing {}; on screen: {:?}", "text:said:period 15", app.screen().texts());
}
