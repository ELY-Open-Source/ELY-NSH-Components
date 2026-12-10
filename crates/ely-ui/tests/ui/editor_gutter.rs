//! 1255 EditorGutter: generated from compose; renders and answers its checks.

use ely_devtools::{editor_gutter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(editor_gutter().lines(vec!["let a = 1;".into(), "let b = 2;".into()]).start(10).changes(vec![0, 1]).on_toggle(move |n: &u32| said.set(format!("bp {n}").into())))))
}

#[test]
fn editor_gutter_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/  11/").unwrap(), "missing {}; on screen: {:?}", "text:/  11/", app.screen().texts());
    app.press("label:/line 11$/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:bp 11").unwrap(), "missing {}; on screen: {:?}", "text:said:bp 11", app.screen().texts());
}
