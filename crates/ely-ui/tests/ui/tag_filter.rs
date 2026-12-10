//! 1344 TagFilter: generated from compose; renders and answers its checks.

use ely_audio::{tag_filter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tag_filter().tags(vec!["Drums".into(), "Vocal".into()]).chosen(vec!["Drums".into()]).matches(42).on_clear(move || said.set("clear".into())))))
}

#[test]
fn tag_filter_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/42/").unwrap(), "missing {}; on screen: {:?}", "text:/42/", app.screen().texts());
    app.press("text:CLEAR TAGS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:clear").unwrap(), "missing {}; on screen: {:?}", "text:said:clear", app.screen().texts());
}
