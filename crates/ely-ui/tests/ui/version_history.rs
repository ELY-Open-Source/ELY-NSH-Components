//! 2069 VersionHistory: generated from compose; renders and answers its checks.

use ely_media::{version_history};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(version_history().versions(vec!["v3".into(), "v2".into()]).on_restore(move |i: &u32| said.set(format!("restore {i}").into())))))
}

#[test]
fn version_history_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RESTORE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:restore 1").unwrap(), "missing {}; on screen: {:?}", "text:said:restore 1", app.screen().texts());
}
