//! 1409 LutBrowser: generated from compose; renders and answers its checks.

use ely_video::{lut_browser};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lut_browser().luts(vec!["Kodak 2383".into(), "Bleach bypass".into()]).sources(vec!["Film print".into(), "Look".into()]).on_apply(move |i: &u32| said.set(format!("lut {i}").into())))))
}

#[test]
fn lut_browser_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/bleach bypass/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:lut 1").unwrap(), "missing {}; on screen: {:?}", "text:said:lut 1", app.screen().texts());
}
