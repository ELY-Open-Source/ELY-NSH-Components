//! 1478 CaptionEditor: generated from compose; renders and answers its checks.

use ely_video::{caption_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(caption_editor().tracks(vec!["English".into()]).cues(vec!["Morning on the pier.".into(), "The boats go out.".into()]).times(vec![0.0, 4.0]).at(5.0).on_cue(move |k: &u32| said.set(format!("cue {k}").into())))))
}

#[test]
fn caption_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MERGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:cue 1").unwrap(), "missing {}; on screen: {:?}", "text:said:cue 1", app.screen().texts());
}
