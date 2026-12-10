//! 1166 PullRequestCard: generated from compose; renders and answers its checks.

use ely_devtools::{pull_request_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pull_request_card().title("Add file tree").number(42).author("ada").checks(vec![3, 4]).on_open(move || said.set("open".into()))))
}

#[test]
fn pull_request_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OPEN PR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open").unwrap(), "missing {}; on screen: {:?}", "text:said:open", app.screen().texts());
}
