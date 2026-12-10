//! 0938 ReadingView: generated from compose; renders and answers its checks.

use ely_education::{reading_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(reading_view().title("Why charts").headings(vec!["Start".into(), "Scale".into()]).bodies(vec!["Charts show shape.".into(), "Axes set scale.".into()]).on_page(move |i: &u32| said.set(format!("page {i}").into()))))
}

#[test]
fn reading_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Charts show shape.").unwrap(), "missing {}; on screen: {:?}", "text:Charts show shape.", app.screen().texts());
    app.press("label:Next").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Axes set scale.").unwrap(), "missing {}; on screen: {:?}", "text:Axes set scale.", app.screen().texts());
    assert!(app.screen().matches("text:said:page 1").unwrap(), "missing {}; on screen: {:?}", "text:said:page 1", app.screen().texts());
}
