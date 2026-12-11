//! 2587 PlaygroundCompare: generated from compose; renders and answers its checks.

use ely_ai::{playground_compare};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(playground_compare().models(vec!["Atlas".into(), "Lumen".into()]).outputs(vec!["Take the 9:10".into(), "Fly at noon".into()]).latencies(vec![1.2, 0.8]))))
}

#[test]
fn playground_compare_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Fly at noon").unwrap(), "missing {}; on screen: {:?}", "text:Fly at noon", app.screen().texts());
    assert!(app.screen().matches("text:/Lumen/i >> nth=0").unwrap(), "missing {}; on screen: {:?}", "text:/Lumen/i >> nth=0", app.screen().texts());
}
