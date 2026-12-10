//! 1769 UnlockScanner: generated from compose; renders and answers its checks.

use ely_travel::{unlock_scanner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(unlock_scanner())))
}

#[test]
fn unlock_scanner_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Vehicle ID/i").unwrap(), "missing {}; on screen: {:?}", "label:/Vehicle ID/i", app.screen().texts());
}
