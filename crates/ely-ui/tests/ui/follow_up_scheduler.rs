//! 0854 FollowUpScheduler: generated from compose; renders and answers its checks.

use ely_medical::{follow_up_scheduler};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(follow_up_scheduler().start("2026-12-14").on_interval(move |i: &u32| said.set(format!("soon {i}").into()))))
}

#[test]
fn follow_up_scheduler_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:1 MONTH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:soon 2").unwrap(), "missing {}; on screen: {:?}", "text:said:soon 2", app.screen().texts());
}
