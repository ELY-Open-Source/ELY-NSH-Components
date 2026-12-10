//! 1868 CommentList: generated from compose; renders and answers its checks.

use ely_social::{comment_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(comment_list().comments(vec!["Nice".into()]).authors(vec!["Mara".into()]).times(vec!["1 h".into()]).total(1).on_sort(move |i: &u32| said.set(format!("sort {i}").into())))))
}

#[test]
fn comment_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NEWEST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sort 1").unwrap(), "missing {}; on screen: {:?}", "text:said:sort 1", app.screen().texts());
}
