//! 0614 CategoryNav: generated from compose; renders and answers its checks.

use ely_commerce::{category_nav};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(category_nav().names(vec!["HOME".into(), "LAMPS".into(), "DESK".into()]).parents(vec![0, 1, 2]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn category_nav_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:HOME").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:LAMPS").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:DESK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 2").unwrap(), "missing {}; on screen: {:?}", "text:said:open 2", app.screen().texts());
}
