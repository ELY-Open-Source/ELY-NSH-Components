//! 2312 RelayEvents: generated from compose; renders and answers its checks.

use ely_energy::{relay_events};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(relay_events().lines(vec!["INFO: Feeder 12 overcurrent pickup".into()]))))
}

#[test]
fn relay_events_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Feeder 12 overcurrent/").unwrap(), "missing {}; on screen: {:?}", "text:/Feeder 12 overcurrent/", app.screen().texts());
}
