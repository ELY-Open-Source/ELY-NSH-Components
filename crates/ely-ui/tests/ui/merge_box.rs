//! 1170 MergeBox: generated from compose; renders and answers its checks.

use ely_devtools::{merge_box};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(merge_box().checks(vec!["Build".into()]).states(vec![0]).on_merge(move |e: &ely_devtools::MergeBoxEvent| { let ely_devtools::MergeBoxEvent::Merge(m, d) = e; said.set(format!("merge {m} {d}").into()) }))))
}

#[test]
fn merge_box_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:READY TO MERGE").unwrap(), "missing {}; on screen: {:?}", "text:READY TO MERGE", app.screen().texts());
    app.press("text:MERGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:merge 0 true").unwrap(), "missing {}; on screen: {:?}", "text:said:merge 0 true", app.screen().texts());
}
