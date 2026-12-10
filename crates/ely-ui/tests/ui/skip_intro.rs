//! 1991 SkipIntro: generated from compose; renders and answers its checks.

use ely_media::{skip_intro};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(skip_intro().at(10.0).start(5.0).end(65.0).on_skip(move |s: &f64| said.set(format!("skip {s}").into())))))
}

#[test]
fn skip_intro_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SKIP INTRO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:skip 65").unwrap(), "missing {}; on screen: {:?}", "text:said:skip 65", app.screen().texts());
}
