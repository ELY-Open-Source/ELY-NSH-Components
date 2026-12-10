//! 1479 TranscriptPanel: generated from compose; renders and answers its checks.

use ely_video::{transcript_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(transcript_panel().speakers(vec!["Ines".into()]).lines(vec!["We start before the light.".into()]).times(vec!["00:01:04".into()]).host("Leo").on_export(move || said.set("export".into())))))
}

#[test]
fn transcript_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/before the light/i").unwrap(), "missing {}; on screen: {:?}", "text:/before the light/i", app.screen().texts());
    app.press("text:EXPORT SRT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:export").unwrap(), "missing {}; on screen: {:?}", "text:said:export", app.screen().texts());
}
