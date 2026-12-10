//! 2068 ArchiveSearch: generated from compose; renders and answers its checks.

use ely_media::{archive_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(archive_search().hits(vec!["Dam opens".into(), "Dam shut".into()]).on_open(move |i: &u32| said.set(format!("hit {i}").into())))))
}

#[test]
fn archive_search_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DAM SHUT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:hit 1").unwrap(), "missing {}; on screen: {:?}", "text:said:hit 1", app.screen().texts());
}
