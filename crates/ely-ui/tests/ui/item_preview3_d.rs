//! 2159 ItemPreview3D: generated from compose; renders and answers its checks.

use ely_game::{item_preview3_d};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(item_preview3_d().name("Cape").on_view(move |i: &u32| said.set(format!("view {i}").into())))))
}

#[test]
fn item_preview3_d_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TOP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:view 2").unwrap(), "missing {}; on screen: {:?}", "text:said:view 2", app.screen().texts());
}
