//! 1208 OnCallSchedule: generated from compose; renders and answers its checks.

use ely_devtools::{on_call_schedule};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(on_call_schedule().start("2026-12-07").shifts(vec![vec!["0".into(), "09:00".into(), "17:00".into(), "Ada".into(), "Primary".into()]]).current("Ada").rotation("Primary").on_page(move || said.set("page".into())))))
}

#[test]
fn on_call_schedule_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:page").unwrap(), "missing {}; on screen: {:?}", "text:said:page", app.screen().texts());
}
