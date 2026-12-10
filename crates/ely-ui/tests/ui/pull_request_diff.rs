//! 1167 PullRequestDiff: generated from compose; renders and answers its checks.

use ely_devtools::{pull_request_diff};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(pull_request_diff().files(vec!["a.rs".into(), "b.rs".into()]).befores(vec!["x".into(), "y".into()]).afters(vec!["x\nz".into(), "w".into()]).on_viewed(move |e: &ely_devtools::PullRequestDiffEvent| { let ely_devtools::PullRequestDiffEvent::Viewed(f, v) = e; said.set(format!("viewed {f} {v}").into()) }))))
}

#[test]
fn pull_request_diff_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:VIEWED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:viewed 0 true").unwrap(), "missing {}; on screen: {:?}", "text:said:viewed 0 true", app.screen().texts());
}
