//! 1061 SampleDataPrompt: generated from compose; renders and answers its checks.

use ely_saas::{sample_data_prompt};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(sample_data_prompt().sets(vec!["CRM".into(), "Support".into()]).on_load(move |i: &u32| said.set(format!("load {i}").into())))))
}

#[test]
fn sample_data_prompt_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUPPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:LOAD SAMPLE DATA").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:load 1").unwrap(), "missing {}; on screen: {:?}", "text:said:load 1", app.screen().texts());
}
