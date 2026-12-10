//! 1388 VideoTrack: generated from compose; renders and answers its checks.

use ely_video::{video_track};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(video_track().name("V1").clips(vec!["Intro".into(), "Pier".into()]).starts(vec![1, 9]).lengths(vec![8, 6]).at(4).on_lock(move |v: &bool| said.set(format!("lock {v}").into())))))
}

#[test]
fn video_track_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:V1").unwrap(), "missing {}; on screen: {:?}", "text:V1", app.screen().texts());
    app.press("text:LOCK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:lock true").unwrap(), "missing {}; on screen: {:?}", "text:said:lock true", app.screen().texts());
}
