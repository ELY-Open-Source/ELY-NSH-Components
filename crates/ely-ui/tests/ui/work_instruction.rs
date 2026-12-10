//! 2230 WorkInstruction: generated from compose; renders and answers its checks.

use ely_industry::{work_instruction};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(work_instruction().steps(vec!["Seat bracket".into(), "Torque bolts".into()]).details(vec!["".into(), "".into()]).on_step(move |i: &u32| said.set(format!("step {i}").into())))))
}

#[test]
fn work_instruction_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CONFIRM STEP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:step 1").unwrap(), "missing {}; on screen: {:?}", "text:said:step 1", app.screen().texts());
}
