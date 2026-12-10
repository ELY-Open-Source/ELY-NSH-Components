//! 1434 ColorLabels: generated from compose; renders and answers its checks.

use ely_video::{color_labels};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(color_labels().names(vec!["Hero".into(), "B-roll".into(), "Interview".into()]).chosen(2).on_filter(move |v: &bool| said.set(format!("filter {v}").into())))))
}

#[test]
fn color_labels_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Interview").unwrap(), "missing {}; on screen: {:?}", "text:Interview", app.screen().texts());
    app.press("text:FILTER BY LABEL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:filter true").unwrap(), "missing {}; on screen: {:?}", "text:said:filter true", app.screen().texts());
}
