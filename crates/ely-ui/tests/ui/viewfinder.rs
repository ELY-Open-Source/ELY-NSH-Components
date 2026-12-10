//! 1444 Viewfinder: generated from compose; renders and answers its checks.

use ely_video::{viewfinder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(viewfinder().settings(vec!["800".into(), "1/50".into(), "f/2.8".into(), "5600K".into()]).on_setting(move |i: &u32| said.set(format!("setting {i}").into())))))
}

#[test]
fn viewfinder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:1/50").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:setting 1").unwrap(), "missing {}; on screen: {:?}", "text:said:setting 1", app.screen().texts());
}
