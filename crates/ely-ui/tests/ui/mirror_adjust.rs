//! 1679 MirrorAdjust: generated from compose; renders and answers its checks.

use ely_car::{mirror_adjust};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mirror_adjust().aim(vec![0.5, 0.5]).on_side(move |i: &u32| said.set(format!("side {i}").into())))))
}

#[test]
fn mirror_adjust_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RIGHT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:side 1").unwrap(), "missing {}; on screen: {:?}", "text:said:side 1", app.screen().texts());
}
