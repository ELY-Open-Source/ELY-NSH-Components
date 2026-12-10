//! 0739 RfScannerScreen: generated from compose; renders and answers its checks.

use ely_logistics::{rf_scanner_screen};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(rf_scanner_screen().lines(vec!["SCAN BIN".into(), "A-01-03".into()]).signal(3).battery(0.6).on_key(move |i: &u32| said.set(format!("key {i}").into()))))
}

#[test]
fn rf_scanner_screen_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:F2 SKIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 1").unwrap(), "missing {}; on screen: {:?}", "text:said:key 1", app.screen().texts());
}
