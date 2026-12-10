//! 1969 FontSizeControl: generated from compose; renders and answers its checks.

use ely_media::{font_size_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(font_size_control().step(2).on_change(move |s: &u32| said.set(format!("size {s}").into())))))
}

#[test]
fn font_size_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Increase font size").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:size 3").unwrap(), "missing {}; on screen: {:?}", "text:said:size 3", app.screen().texts());
}
