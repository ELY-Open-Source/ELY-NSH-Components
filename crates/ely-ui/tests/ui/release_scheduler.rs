//! 1385 ReleaseScheduler: generated from compose; renders and answers its checks.

use ely_audio::{release_scheduler};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(release_scheduler().date("2026-12-18").stores(vec!["Spotify".into(), "Bandcamp".into()]).on_schedule(move || said.set("schedule".into())))))
}

#[test]
fn release_scheduler_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SCHEDULE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:schedule").unwrap(), "missing {}; on screen: {:?}", "text:said:schedule", app.screen().texts());
}
