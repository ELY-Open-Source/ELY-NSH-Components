//! 2354 IsolationStatus: generated from compose; renders and answers its checks.

use ely_energy::{isolation_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(isolation_status().resistance(0.4).limit(1.0))))
}

#[test]
fn isolation_status_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Ground fault Fault/i").unwrap(), "missing {}; on screen: {:?}", "label:/Ground fault Fault/i", app.screen().texts());
}
