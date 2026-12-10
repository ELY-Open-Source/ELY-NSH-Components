//! 1173 IssueDetail: generated from compose; renders and answers its checks.

use ely_devtools::{issue_detail};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(issue_detail().title("Crash on load").number(7).report("It crashes.").facts(vec!["ada".into(), "bug".into(), "v2".into()]).on_toggle(move |b: &bool| said.set(format!("closed {b}").into())))))
}

#[test]
fn issue_detail_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CLOSE ISSUE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:closed true").unwrap(), "missing {}; on screen: {:?}", "text:said:closed true", app.screen().texts());
    assert!(app.screen().matches("text:CLOSED").unwrap(), "missing {}; on screen: {:?}", "text:CLOSED", app.screen().texts());
}
