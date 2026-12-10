//! 0860 OrderEntryPanel: generated from compose; renders and answers its checks.

use ely_medical::{order_entry_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_entry_panel().catalog(vec!["CBC".into(), "Chest X-ray".into()])))
}

#[test]
fn order_entry_panel_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:STAT").unwrap(), "missing {}; on screen: {:?}", "text:STAT", app.screen().texts());
}
