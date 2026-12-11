//! 2311 ContingencyList: generated from compose; renders and answers its checks.

use ely_energy::{contingency_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(contingency_list().outages(vec!["Line A–B".into(), "T2".into()]).elements(vec!["Line C–D".into(), "T1".into()]).loading(vec![92.0, 118.0]))))
}

#[test]
fn contingency_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Line A–B").unwrap(), "missing {}; on screen: {:?}", "text:Line A–B", app.screen().texts());
    app.press("label:Violations").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:Line A–B").unwrap(), "still shows {}; on screen: {:?}", "text:Line A–B", app.screen().texts());
    assert!(app.screen().matches("text:118%").unwrap(), "missing {}; on screen: {:?}", "text:118%", app.screen().texts());
}
