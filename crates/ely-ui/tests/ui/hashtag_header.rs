//! 1875 HashtagHeader: generated from compose; renders and answers its checks.

use ely_social::{hashtag_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hashtag_header().tag("nightsky").related(vec!["moon".into()]).on_open(move |i: &u32| said.set(format!("tag {i}").into())))))
}

#[test]
fn hashtag_header_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:#MOON").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tag 0").unwrap(), "missing {}; on screen: {:?}", "text:said:tag 0", app.screen().texts());
}
