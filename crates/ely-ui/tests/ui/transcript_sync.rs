//! 2003 TranscriptSync: generated from compose; renders and answers its checks.

use ely_media::{transcript_sync};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(transcript_sync().lines(vec!["Hello there".into(), "Deep water".into()]).times(vec![0.0, 5.0]).on_seek(move |s: &f64| said.set(format!("seek {s}").into())))))
}

#[test]
fn transcript_sync_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Deep water").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:seek 5").unwrap(), "missing {}; on screen: {:?}", "text:said:seek 5", app.screen().texts());
}
