//! 2019 VisibilitySelector: generated from compose; renders and answers its checks.

use ely_media::{visibility_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(visibility_selector().on_change(move |i: &u32| said.set(format!("seen {i}").into())))))
}

#[test]
fn visibility_selector_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PRIVATE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:seen 3").unwrap(), "missing {}; on screen: {:?}", "text:said:seen 3", app.screen().texts());
}
