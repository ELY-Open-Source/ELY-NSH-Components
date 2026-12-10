//! 1152 MaintenanceNotice: generated from compose; renders and answers its checks.

use ely_saas::{maintenance_notice};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(maintenance_notice().title("Database upgrade").starts(1.0).window("Sun 02:00–03:00 UTC").parts(vec!["API".into()]).on_subscribe(move || said.set("sub".into()))))
}

#[test]
fn maintenance_notice_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:IN PROGRESS").unwrap(), "missing {}; on screen: {:?}", "text:IN PROGRESS", app.screen().texts());
    app.press("text:SUBSCRIBE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sub").unwrap(), "missing {}; on screen: {:?}", "text:said:sub", app.screen().texts());
}
