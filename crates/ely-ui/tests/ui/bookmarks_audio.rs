//! 2007 BookmarksAudio: generated from compose; renders and answers its checks.

use ely_media::{bookmarks_audio};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bookmarks_audio().times(vec![75.0]).notes(vec!["Good bit".into()]).on_jump(move |s: &f64| said.set(format!("jump {s}").into())))))
}

#[test]
fn bookmarks_audio_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:GOOD BIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:jump 75").unwrap(), "missing {}; on screen: {:?}", "text:said:jump 75", app.screen().texts());
}
