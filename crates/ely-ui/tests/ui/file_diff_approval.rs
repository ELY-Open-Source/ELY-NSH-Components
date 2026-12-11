//! 2558 FileDiffApproval: generated from compose; renders and answers its checks.

use ely_ai::{file_diff_approval};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(file_diff_approval().file("fares.py").before(vec!["rate = 1.0".into()]).after(vec!["rate = 1.04".into()]).on_approve(move || said.set("approve".into())))))
}

#[test]
fn file_diff_approval_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/fares\\.py/i").unwrap(), "missing {}; on screen: {:?}", "text:/fares\\.py/i", app.screen().texts());
    app.press("text:APPLY DIFF").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:approve").unwrap(), "missing {}; on screen: {:?}", "text:said:approve", app.screen().texts());
}
