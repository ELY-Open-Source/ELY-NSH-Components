//! 1984 DanmakuLayer: generated from compose; renders and answers its checks.

use ely_media::{danmaku_layer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(danmaku_layer().comments(vec!["wow".into(), "nice".into()]).on_show(move |v: &bool| said.set(format!("show {v}").into())))))
}

#[test]
fn danmaku_layer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Show comments overlay").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:show false").unwrap(), "missing {}; on screen: {:?}", "text:said:show false", app.screen().texts());
}
