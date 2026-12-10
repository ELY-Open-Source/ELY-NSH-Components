//! 2070 PublishChecklist: generated from compose; renders and answers its checks.

use ely_media::{publish_checklist};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(publish_checklist().items(vec!["Byline".into(), "Photo".into()]).required(vec![0]).on_publish(move || said.set("publish".into())))))
}

#[test]
fn publish_checklist_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Byline").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:PUBLISH STORY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:publish").unwrap(), "missing {}; on screen: {:?}", "text:said:publish", app.screen().texts());
}
