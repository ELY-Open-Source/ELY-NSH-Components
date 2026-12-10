//! 1224 SqlEditor: generated from compose; renders and answers its checks.

use ely_devtools::{sql_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(sql_editor().value("select 1;").connection("pg://local").history(vec!["select now();".into()]).on_run(move |q: &String| said.set(format!("run {q}").into())))))
}

#[test]
fn sql_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RUN SQL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run select 1;").unwrap(), "missing {}; on screen: {:?}", "text:said:run select 1;", app.screen().texts());
}
