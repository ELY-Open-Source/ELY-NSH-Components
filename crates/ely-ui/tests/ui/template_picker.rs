//! 2028 TemplatePicker: generated from compose; renders and answers its checks.

use ely_media::{template_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(template_picker().names(vec!["Vlog".into(), "Review".into()]).on_use(move |i: &u32| said.set(format!("use {i}").into())))))
}

#[test]
fn template_picker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:REVIEW").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:USE TEMPLATE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:use 1").unwrap(), "missing {}; on screen: {:?}", "text:said:use 1", app.screen().texts());
}
