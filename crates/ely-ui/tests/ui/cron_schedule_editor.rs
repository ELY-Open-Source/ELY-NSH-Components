//! 1194 CronScheduleEditor: generated from compose; renders and answers its checks.

use ely_devtools::{cron_schedule_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cron_schedule_editor().value("*/5 * * * *").on_change(move |v: &String| said.set(format!("cron {v}").into()))))
}

#[test]
fn cron_schedule_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DAILY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:cron 0 0 * * *").unwrap(), "missing {}; on screen: {:?}", "text:said:cron 0 0 * * *", app.screen().texts());
}
