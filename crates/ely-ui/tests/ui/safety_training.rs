//! 2279 SafetyTraining: generated from compose; renders and answers its checks.

use ely_industry::{safety_training};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(safety_training().person("R. Ortiz").courses(vec!["Lockout".into()]).progress(vec![40.0]).due(vec!["May 1".into()]).overdue(1).on_start(move |i: &u32| said.set(format!("start {i}").into())))))
}

#[test]
fn safety_training_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Lockout/").unwrap(), "missing {}; on screen: {:?}", "label:/Lockout/", app.screen().texts());
    app.press("text:LAUNCH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:start 0").unwrap(), "missing {}; on screen: {:?}", "text:said:start 0", app.screen().texts());
}
