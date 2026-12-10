//! 0888 AudiogramChart: generated from compose; renders and answers its checks.

use ely_medical::{audiogram_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(audiogram_chart().frequencies(vec!["500".into(), "1k".into()]).right(vec![10.0, 20.0]).left(vec![30.0, 50.0])))
}

#[test]
fn audiogram_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^15 DB/").unwrap(), "missing {}; on screen: {:?}", "text:/^15 DB/", app.screen().texts());
}
