//! 1343 SampleBrowser: generated from compose; renders and answers its checks.

use ely_audio::{sample_browser};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sample_browser().names(vec!["Kick 01".into(), "Clap 03".into()]).lengths(vec!["0.4 s".into(), "0.6 s".into()]).peaks(vec![vec![0.9, 0.1], vec![0.6, 0.3]]).on_use(move |i: &u32| said.set(format!("use {i}").into())))))
}

#[test]
fn sample_browser_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/clap 03/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:USE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:use 1").unwrap(), "missing {}; on screen: {:?}", "text:said:use 1", app.screen().texts());
}
