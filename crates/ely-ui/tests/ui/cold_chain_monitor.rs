//! 0778 ColdChainMonitor: generated from compose; renders and answers its checks.

use ely_logistics::{cold_chain_monitor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cold_chain_monitor().compartments(vec!["FRONT".into(), "REAR".into()]).temperatures(vec![3.0, 9.2]).limits(vec![2.0, 8.0])))
}

#[test]
fn cold_chain_monitor_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:COLD-CHAIN ALARM").unwrap(), "missing {}; on screen: {:?}", "text:COLD-CHAIN ALARM", app.screen().texts());
    assert!(app.screen().matches("text:9.2").unwrap(), "missing {}; on screen: {:?}", "text:9.2", app.screen().texts());
}
