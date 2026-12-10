//! 1612 DiagnosticsPanel: generated from compose; renders and answers its checks.

use ely_home::{diagnostics_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(diagnostics_panel().report("{\"rssi\": -61}").on_act(move |i: &u32| said.set(format!("act {i}").into())))))
}

#[test]
fn diagnostics_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:act 0").unwrap(), "missing {}; on screen: {:?}", "text:said:act 0", app.screen().texts());
}
