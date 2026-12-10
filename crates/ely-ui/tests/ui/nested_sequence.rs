//! 1405 NestedSequence: generated from compose; renders and answers its checks.

use ely_video::{nested_sequence};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(nested_sequence().path(vec!["Main edit".into(), "Opening".into()]).clips(vec!["Pier wide".into()]).lengths(vec!["0:08".into()]).on_flatten(move || said.set("flatten".into())))))
}

#[test]
fn nested_sequence_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/opening/i").unwrap(), "missing {}; on screen: {:?}", "text:/opening/i", app.screen().texts());
    app.press("text:FLATTEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:flatten").unwrap(), "missing {}; on screen: {:?}", "text:said:flatten", app.screen().texts());
}
