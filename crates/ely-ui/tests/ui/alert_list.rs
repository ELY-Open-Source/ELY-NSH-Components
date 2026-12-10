//! 0461 AlertList: generated from compose; renders and answers its checks.

use ely_finance::{alert_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(alert_list().alerts(vec!["AAPL ABOVE 200".into()]).states(vec!["ACTIVE".into()])))
}

#[test]
fn alert_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:AAPL ABOVE 200").unwrap(), "missing {}; on screen: {:?}", "text:AAPL ABOVE 200", app.screen().texts());
}
