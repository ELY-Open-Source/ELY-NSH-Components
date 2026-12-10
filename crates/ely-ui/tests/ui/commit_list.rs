//! 1163 CommitList: generated from compose; renders and answers its checks.

use ely_devtools::{commit_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(commit_list().messages(vec!["Fix build".into(), "Add tree".into()]).authors(vec!["Ada".into(), "Lin".into()]).hashes(vec!["a1b2".into(), "c3d4".into()]).times(vec!["2h".into(), "1d".into()]).on_more(move || said.set("more".into())))))
}

#[test]
fn commit_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LOAD MORE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:more").unwrap(), "missing {}; on screen: {:?}", "text:said:more", app.screen().texts());
}
