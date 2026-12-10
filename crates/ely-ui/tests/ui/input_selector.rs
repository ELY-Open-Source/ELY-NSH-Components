//! 1331 InputSelector: generated from compose; renders and answers its checks.

use ely_audio::{input_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(input_selector().inputs(vec!["In 1".into(), "In 2".into()]).on_input(move |i: &u32| said.set(format!("input {i}").into())))))
}

#[test]
fn input_selector_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/in 2/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:input 1").unwrap(), "missing {}; on screen: {:?}", "text:said:input 1", app.screen().texts());
}
