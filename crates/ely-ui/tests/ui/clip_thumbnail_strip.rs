//! 1390 ClipThumbnailStrip: generated from compose; renders and answers its checks.

use ely_video::{clip_thumbnail_strip};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(clip_thumbnail_strip().frames(vec!["a.png".into(), "b.png".into(), "c.png".into()]).times(vec!["00:00".into(), "00:04".into(), "00:08".into()]))))
}

#[test]
fn clip_thumbnail_strip_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:00:04").unwrap(), "missing {}; on screen: {:?}", "text:00:04", app.screen().texts());
}
