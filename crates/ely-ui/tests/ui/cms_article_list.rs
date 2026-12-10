//! 2052 CmsArticleList: generated from compose; renders and answers its checks.

use ely_media::{cms_article_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cms_article_list().pages(3).on_filter(move |i: &u32| said.set(format!("state {i}").into())))))
}

#[test]
fn cms_article_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:REVIEW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:state 2").unwrap(), "missing {}; on screen: {:?}", "text:said:state 2", app.screen().texts());
}
