//! 1387 VideoTimeline: generated from compose; renders and answers its checks.

use ely_video::{video_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(video_timeline().tracks(vec!["V1".into(), "A1".into()]).clips(vec!["Intro".into()]).blocks(vec![0, 0, 0, 8]).at(30.0).duration(120.0).on_zoom(move |i: &u32| said.set(format!("zoom {i}").into())))))
}

#[test]
fn video_timeline_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/00:00:30:00/").unwrap(), "missing {}; on screen: {:?}", "label:/00:00:30:00/", app.screen().texts());
    app.press("text:1M").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:zoom 1").unwrap(), "missing {}; on screen: {:?}", "text:said:zoom 1", app.screen().texts());
}
