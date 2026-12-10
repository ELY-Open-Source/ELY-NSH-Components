//! 0896 PillReminder: generated from compose; renders and answers its checks.

use ely_medical::{pill_reminder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pill_reminder().medicine("METFORMIN 500 MG").time("08:00").lit(true).on_snooze(move |m: &u32| said.set(format!("snooze {m}").into()))))
}

#[test]
fn pill_reminder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:30 MIN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:snooze 30").unwrap(), "missing {}; on screen: {:?}", "text:said:snooze 30", app.screen().texts());
}
