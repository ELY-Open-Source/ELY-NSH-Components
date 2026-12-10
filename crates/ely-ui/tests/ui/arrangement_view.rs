//! 1273 ArrangementView: generated from compose; renders and answers its checks.

use ely_audio::{arrangement_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(arrangement_view().sections(vec!["Intro".into(), "Verse".into()]).tracks(vec!["Drums".into(), "Bass".into()]).blocks(vec![0, 0, 0, 4, 1, 1, 4, 8]).bars(16).on_play(move |on: &bool| said.set(format!("play {on}").into())))))
}

#[test]
fn arrangement_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Play").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:play true").unwrap(), "missing {}; on screen: {:?}", "text:said:play true", app.screen().texts());
}
