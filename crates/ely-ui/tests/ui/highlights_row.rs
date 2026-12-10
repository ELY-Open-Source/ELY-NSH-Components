//! 1887 HighlightsRow: generated from compose; renders and answers its checks.

use ely_social::{highlights_row};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(highlights_row().names(vec!["Trips".into()]).covers(vec!["a.png".into()]).on_add(move || said.set("add".into())))))
}

#[test]
fn highlights_row_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:New highlight").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add").unwrap(), "missing {}; on screen: {:?}", "text:said:add", app.screen().texts());
}
