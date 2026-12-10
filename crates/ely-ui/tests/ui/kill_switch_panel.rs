//! 0455 KillSwitchPanel: generated from compose; renders and answers its checks.

use ely_finance::{kill_switch_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(kill_switch_panel().halted(true).working(3).on_resume(move || said.set("resume".into()))))
}

#[test]
fn kill_switch_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Desk status Halted").unwrap(), "missing {}; on screen: {:?}", "label:Desk status Halted", app.screen().texts());
    app.press("text:RESUME TRADING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resume").unwrap(), "missing {}; on screen: {:?}", "text:said:resume", app.screen().texts());
}
