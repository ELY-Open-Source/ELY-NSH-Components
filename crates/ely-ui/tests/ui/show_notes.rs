//! 1997 ShowNotes: generated from compose; renders and answers its checks.

use ely_media::{show_notes};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(show_notes().stamps(vec!["00:00".into(), "12:30".into()]).on_seek(move |i: &u32| said.set(format!("seek {i}").into())))))
}

#[test]
fn show_notes_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:12:30").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:seek 1").unwrap(), "missing {}; on screen: {:?}", "text:said:seek 1", app.screen().texts());
}
