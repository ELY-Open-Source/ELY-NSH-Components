//! 1225 QueryResultGrid: generated from compose; renders and answers its checks.

use ely_devtools::{query_result_grid};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(query_result_grid().columns(vec!["id".into()]).rows((1..=60).map(|i| vec![SharedString::from(i.to_string())]).collect::<Vec<_>>()).millis(12.0))))
}

#[test]
fn query_result_grid_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.screen().matches("text:/^55$/").unwrap(), "still shows {}; on screen: {:?}", "text:/^55$/", app.screen().texts());
    app.press("label:Next").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^55$/").unwrap(), "missing {}; on screen: {:?}", "text:/^55$/", app.screen().texts());
}
