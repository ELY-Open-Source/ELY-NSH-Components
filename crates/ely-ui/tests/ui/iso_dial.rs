//! 1447 IsoDial: generated from compose; renders and answers its checks.

use ely_video::{iso_dial};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(iso_dial().steps(vec!["100".into(), "400".into(), "1600".into()]).value(1).on_auto(move |v: &bool| said.set(format!("auto {v}").into())))))
}

#[test]
fn iso_dial_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:AUTO ISO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:auto true").unwrap(), "missing {}; on screen: {:?}", "text:said:auto true", app.screen().texts());
}
