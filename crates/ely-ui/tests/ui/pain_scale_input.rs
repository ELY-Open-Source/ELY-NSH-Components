//! 0868 PainScaleInput: generated from compose; renders and answers its checks.

use ely_medical::{PainScaleInputEvent, pain_scale_input};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pain_scale_input().places(vec!["Head".into()]).on_record(move |e: &PainScaleInputEvent| { let PainScaleInputEvent::Record(s, _) = e; said.set(format!("record {s}").into()) })))
}

#[test]
fn pain_scale_input_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:No pain").unwrap(), "missing {}; on screen: {:?}", "text:No pain", app.screen().texts());
    app.press("text:RECORD PAIN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:record 0").unwrap(), "missing {}; on screen: {:?}", "text:said:record 0", app.screen().texts());
}
