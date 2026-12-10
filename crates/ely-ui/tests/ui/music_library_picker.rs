//! 1442 MusicLibraryPicker: generated from compose; renders and answers its checks.

use ely_video::{music_library_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(music_library_picker().moods(vec!["Calm".into()]).tracks(vec!["Low Tide".into(), "Gull Song".into()]).lengths(vec!["3:05".into(), "2:40".into()]).on_use(move |i: &u32| said.set(format!("use {i}").into())))))
}

#[test]
fn music_library_picker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ADD TO TIMELINE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:use 0").unwrap(), "missing {}; on screen: {:?}", "text:said:use 0", app.screen().texts());
}
