//! 1437 DuplicateFinder: generated from compose; renders and answers its checks.

use ely_video::{duplicate_finder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(duplicate_finder().rows(vec![vec!["A001.mov".into(), "2 GB".into(), "Day 1".into()], vec!["A001 copy.mov".into(), "2 GB".into(), "Exports".into()]]).depths(vec![0, 1]).on_resolve(move |k: &u32| said.set(format!("resolve {k}").into())))))
}

#[test]
fn duplicate_finder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:REMOVE COPIES").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resolve 1").unwrap(), "missing {}; on screen: {:?}", "text:said:resolve 1", app.screen().texts());
}
