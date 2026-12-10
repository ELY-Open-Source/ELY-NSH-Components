//! 1513 TvRemote: generated from compose; renders and answers its checks.

use ely_home::{tv_remote};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tv_remote().on_key(move |k: &u32| said.set(format!("key {k}").into())))))
}

#[test]
fn tv_remote_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 4").unwrap(), "missing {}; on screen: {:?}", "text:said:key 4", app.screen().texts());
}
