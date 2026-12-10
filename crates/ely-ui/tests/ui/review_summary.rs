//! 0599 ReviewSummary: generated from compose; renders and answers its checks.

use ely_commerce::{review_summary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(review_summary().average(4.6).counts(vec![120, 40, 10, 3, 2]).on_filter(move |n: &u32| said.set(format!("stars {n}").into()))))
}

#[test]
fn review_summary_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:120").unwrap(), "missing {}; on screen: {:?}", "text:120", app.screen().texts());
}
