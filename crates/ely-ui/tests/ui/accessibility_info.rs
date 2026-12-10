//! 1760 AccessibilityInfo: generated from compose; renders and answers its checks.

use ely_travel::{accessibility_info};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(accessibility_info().note("Ask staff at the ticket hall"))))
}

#[test]
fn accessibility_info_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/ask staff at the ticket hall/i").unwrap(), "missing {}; on screen: {:?}", "text:/ask staff at the ticket hall/i", app.screen().texts());
}
