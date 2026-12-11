//! 2438 CaseLifecycle: generated from compose; renders and answers its checks.

use ely_gov::{case_lifecycle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(case_lifecycle().case("Case 20412").times(vec!["Dec 2 09:10".into()]).current(2).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn case_lifecycle_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Case 20412$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Case 20412$/i", app.screen().texts());
    app.press("text:REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
