//! 2018 ScheduledPublish: generated from compose; renders and answers its checks.

use ely_media::{scheduled_publish};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(scheduled_publish().when("2026-12-18T09:00").zone("CET").on_schedule(move |w: &String| said.set(format!("at {w}").into())))))
}

#[test]
fn scheduled_publish_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SCHEDULE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:at 2026-12-18T09:00").unwrap(), "missing {}; on screen: {:?}", "text:said:at 2026-12-18T09:00", app.screen().texts());
}
