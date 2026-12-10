//! 1278 MarkerRuler: generated from compose; renders and answers its checks.

use ely_audio::{marker_ruler};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(marker_ruler().names(vec!["Intro".into(), "Drop".into()]).times(vec![0.0, 32.0]).duration(120.0).on_jump(move |i: &u32| said.set(format!("jump {i}").into())))))
}

#[test]
fn marker_ruler_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DROP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:jump 1").unwrap(), "missing {}; on screen: {:?}", "text:said:jump 1", app.screen().texts());
}
