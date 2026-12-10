//! 1042 ItemAnalysis: generated from compose; renders and answers its checks.

use ely_education::{item_analysis};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(item_analysis().rows(vec![vec!["Q7".into(), "0.91".into(), "0.05".into(), "Review".into()]]).on_select(move |i: &u32| said.set(format!("q {i}").into()))))
}

#[test]
fn item_analysis_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Q7").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:q 0").unwrap(), "missing {}; on screen: {:?}", "text:said:q 0", app.screen().texts());
}
