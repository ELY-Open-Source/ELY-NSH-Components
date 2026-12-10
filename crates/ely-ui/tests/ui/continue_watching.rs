//! 1987 ContinueWatching: generated from compose; renders and answers its checks.

use ely_media::{continue_watching};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(continue_watching().titles(vec!["Kites".into()]).watched(vec![0.4]).on_remove(move |i: &u32| said.set(format!("drop {i}").into())))))
}

#[test]
fn continue_watching_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:REMOVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:drop 0").unwrap(), "missing {}; on screen: {:?}", "text:said:drop 0", app.screen().texts());
}
