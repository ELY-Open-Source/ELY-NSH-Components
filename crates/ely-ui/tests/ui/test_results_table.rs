//! 1184 TestResultsTable: generated from compose; renders and answers its checks.

use ely_devtools::{test_results_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(test_results_table().tests(vec!["parses".into(), "renders".into()]).suites(vec!["core".into(), "ui".into()]).results(vec![0, 1]).millis(vec![12.0, 40.0]).on_open(move |i: &u32| said.set(format!("test {i}").into())))))
}

#[test]
fn test_results_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FAILED >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:parses").unwrap(), "still shows {}; on screen: {:?}", "text:parses", app.screen().texts());
    app.press("text:renders").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:test 1").unwrap(), "missing {}; on screen: {:?}", "text:said:test 1", app.screen().texts());
}
