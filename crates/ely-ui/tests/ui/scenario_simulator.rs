//! 0454 ScenarioSimulator: generated from compose; renders and answers its checks.

use ely_finance::{scenario_simulator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scenario_simulator().classes(vec!["EQ".into()]).sensitivities(vec![vec![1000.0, 0.0, 0.0]])))
}

#[test]
fn scenario_simulator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = nsh_core::platform::Os::MacOs).unwrap();
    assert!(app.screen().matches("label:Equity shock").unwrap(), "missing {}; on screen: {:?}", "label:Equity shock", app.screen().texts());
    app.press_key("tab").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("right").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:Simulated P&L +1000").unwrap(), "missing {}; on screen: {:?}", "label:Simulated P&L +1000", app.screen().texts());
}
