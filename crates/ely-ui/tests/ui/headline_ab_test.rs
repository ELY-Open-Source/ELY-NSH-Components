//! 2058 HeadlineAbTest: generated from compose; renders and answers its checks.

use ely_media::{headline_ab_test};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(headline_ab_test().headlines(vec!["A".into(), "B".into()]).views(vec![100, 100]).clicks(vec![5, 9]).on_keep(move |i: &u32| said.set(format!("keep {i}").into())))))
}

#[test]
fn headline_ab_test_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LEADING").unwrap(), "missing {}; on screen: {:?}", "text:LEADING", app.screen().texts());
    app.press("text:KEEP WINNER >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:keep 1").unwrap(), "missing {}; on screen: {:?}", "text:said:keep 1", app.screen().texts());
}
