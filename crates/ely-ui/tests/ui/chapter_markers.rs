//! 1981 ChapterMarkers: generated from compose; renders and answers its checks.

use ely_media::{chapter_markers};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chapter_markers().length(600.0).starts(vec![0.0, 120.0]).names(vec!["Intro".into(), "Build".into()]).on_seek(move |s: &f64| said.set(format!("seek {s}").into())))))
}

#[test]
fn chapter_markers_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BUILD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:seek 120").unwrap(), "missing {}; on screen: {:?}", "text:said:seek 120", app.screen().texts());
}
