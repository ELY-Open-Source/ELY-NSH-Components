//! 2268 SafetyPermit: generated from compose; renders and answers its checks.

use ely_industry::{safety_permit};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(safety_permit().number("PTW-1188").work("Hot work on L-12").hazards(vec!["Fire watch posted".into()]))))
}

#[test]
fn safety_permit_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/PTW-1188/i").unwrap(), "missing {}; on screen: {:?}", "text:/PTW-1188/i", app.screen().texts());
    assert!(app.screen().matches("text:/^Hot work on L\\-12$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Hot work on L\\-12$/i", app.screen().texts());
}
