//! 0704 WaybillCard: generated from compose; renders and answers its checks.

use ely_logistics::{waybill_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(waybill_card().number("1Z999AA1").carrier("NORDPOST").details(vec!["OSLO".into(), "BERGEN".into(), "EXPRESS".into()]).status("IN TRANSIT").on_track(move || said.set("track".into()))))
}

#[test]
fn waybill_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:BERGEN").unwrap(), "missing {}; on screen: {:?}", "text:BERGEN", app.screen().texts());
    app.press("text:TRACK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:track").unwrap(), "missing {}; on screen: {:?}", "text:said:track", app.screen().texts());
}
