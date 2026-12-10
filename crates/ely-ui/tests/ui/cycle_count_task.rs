//! 0732 CycleCountTask: generated from compose; renders and answers its checks.

use ely_logistics::{CycleCountTaskEvent, cycle_count_task};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cycle_count_task().bin("A-01-03").sku("LAMP-OAK").system(12.0).on_submit(move |e: &CycleCountTaskEvent| { let CycleCountTaskEvent::Submit(n, _) = e; said.set(format!("count {n}").into()) })))
}

#[test]
fn cycle_count_task_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:POST COUNT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:count 0").unwrap(), "missing {}; on screen: {:?}", "text:said:count 0", app.screen().texts());
    assert!(app.screen().matches("text:VARIANCE").unwrap(), "missing {}; on screen: {:?}", "text:VARIANCE", app.screen().texts());
}
