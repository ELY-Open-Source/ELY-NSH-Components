//! 1417 TextTitleEditor: generated from compose; renders and answers its checks.

use ely_video::{text_title_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(text_title_editor().text("The Long Shore").fonts(vec!["Inter".into(), "Garamond".into()]).points(72.0).on_align(move |i: &u32| said.set(format!("align {i}").into())))))
}

#[test]
fn text_title_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RIGHT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:align 2").unwrap(), "missing {}; on screen: {:?}", "text:said:align 2", app.screen().texts());
}
