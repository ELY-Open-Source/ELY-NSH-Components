//! 1222 SdkSnippetTabs: generated from compose; renders and answers its checks.

use ely_devtools::{sdk_snippet_tabs};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sdk_snippet_tabs().languages(vec!["Rust".into(), "Go".into()]).installs(vec!["cargo add ely".into(), "go get ely".into()]).snippets(vec!["ely::run()".into(), "ely.Run()".into()])))
}

#[test]
fn sdk_snippet_tabs_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:GO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:go get ely").unwrap(), "missing {}; on screen: {:?}", "text:go get ely", app.screen().texts());
}
