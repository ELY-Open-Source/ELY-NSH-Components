//! 1999 SkipButtons: generated from compose; renders and answers its checks.

use ely_media::{skip_buttons};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(skip_buttons().at(60.0).length(600.0).back(15).ahead(30).on_skip(move |s: &f64| said.set(format!("at {s}").into())))))
}

#[test]
fn skip_buttons_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/30/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:at 90").unwrap(), "missing {}; on screen: {:?}", "text:said:at 90", app.screen().texts());
}
