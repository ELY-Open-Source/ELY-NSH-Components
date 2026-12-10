//! 2262 AlarmBanner: generated from compose; renders and answers its checks.

use ely_industry::{alarm_banner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_banner().message("TI-201 high temperature").count(3).on_acknowledge(move || said.set("ack".into())))))
}

#[test]
fn alarm_banner_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/TI-201 high temperature/").unwrap(), "missing {}; on screen: {:?}", "text:/TI-201 high temperature/", app.screen().texts());
    app.press("text:ACKNOWLEDGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ack").unwrap(), "missing {}; on screen: {:?}", "text:said:ack", app.screen().texts());
}
