//! 2615 ScheduleTrigger: generated from compose; renders and answers its checks.

use ely_ai::{ScheduleTriggerEvent, schedule_trigger};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(schedule_trigger().time("09:00").next(vec!["Mon 09:00".into()]).on_change(move |e: &ScheduleTriggerEvent| { let ScheduleTriggerEvent::Change(k, _, _) = e; said.set(format!("every {k}").into()) }))))
}

#[test]
fn schedule_trigger_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Mon 09:00$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Mon 09:00$/i", app.screen().texts());
    app.press("text:WEEKLY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:every 2").unwrap(), "missing {}; on screen: {:?}", "text:said:every 2", app.screen().texts());
}
