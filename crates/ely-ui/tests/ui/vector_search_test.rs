//! 2573 VectorSearchTest: generated from compose; renders and answers its checks.

use ely_ai::{vector_search_test};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vector_search_test().collections(vec!["docs".into()]).points(vec![vec![0.0, 0.1, 0.2], vec![1.0, 0.3, 0.1]]).results(vec!["Refund policy".into()]).scores(vec!["0.91".into()]))))
}

#[test]
fn vector_search_test_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Refund policy$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Refund policy$/i", app.screen().texts());
    assert!(app.screen().matches("text:0.91").unwrap(), "missing {}; on screen: {:?}", "text:0.91", app.screen().texts());
}
