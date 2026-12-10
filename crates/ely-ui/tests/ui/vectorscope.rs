//! 1410 Vectorscope: generated from compose; renders and answers its checks.

use ely_video::{vectorscope};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vectorscope().values(vec![30.0, 12.0, 8.0, 20.0, 15.0, 40.0]).on_zoom(move |i: &u32| said.set(format!("zoom {i}").into())))))
}

#[test]
fn vectorscope_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:2×").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:zoom 1").unwrap(), "missing {}; on screen: {:?}", "text:said:zoom 1", app.screen().texts());
}
