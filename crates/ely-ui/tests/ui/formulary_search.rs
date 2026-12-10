//! 0905 FormularySearch: generated from compose; renders and answers its checks.

use ely_medical::{formulary_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(formulary_search().rows(vec![vec!["Atorvastatin".into(), "1".into(), "No".into(), "90/30d".into()], vec!["Adalimumab".into(), "3".into(), "Yes".into(), "2/28d".into()]])))
}

#[test]
fn formulary_search_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Adalimumab").unwrap(), "missing {}; on screen: {:?}", "text:Adalimumab", app.screen().texts());
    app.press("text:TIER 1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:Adalimumab").unwrap(), "still shows {}; on screen: {:?}", "text:Adalimumab", app.screen().texts());
}
