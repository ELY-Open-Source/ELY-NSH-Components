//! 2017 TagsInput: generated from compose; renders and answers its checks.

use ely_media::{tags_input};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tags_input().limit(15).suggestions(vec!["kites".into()]).on_change(move |t: &Vec<SharedString>| said.set(format!("tags {}", t.len()).into())))))
}

#[test]
fn tags_input_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:KITES").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tags 1").unwrap(), "missing {}; on screen: {:?}", "text:said:tags 1", app.screen().texts());
}
