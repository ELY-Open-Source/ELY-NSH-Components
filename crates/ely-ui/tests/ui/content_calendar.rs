//! 2021 ContentCalendar: generated from compose; renders and answers its checks.

use ely_media::{content_calendar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(content_calendar().on_view(move |i: &u32| said.set(format!("view {i}").into())))))
}

#[test]
fn content_calendar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:AGENDA").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:view 1").unwrap(), "missing {}; on screen: {:?}", "text:said:view 1", app.screen().texts());
}
