//! 2063 TopContentTable: generated from compose; renders and answers its checks.

use ely_media::{top_content_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(top_content_table().on_span(move |i: &u32| said.set(format!("span {i}").into())))))
}

#[test]
fn top_content_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:7 DAYS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:span 1").unwrap(), "missing {}; on screen: {:?}", "text:said:span 1", app.screen().texts());
}
