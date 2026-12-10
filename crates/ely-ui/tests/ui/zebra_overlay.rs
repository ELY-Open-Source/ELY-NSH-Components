//! 1452 ZebraOverlay: generated from compose; renders and answers its checks.

use ely_video::{zebra_overlay};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(zebra_overlay().level(95.0).on_show(move |v: &bool| said.set(format!("show {v}").into())))))
}

#[test]
fn zebra_overlay_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Zebra stripes/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:show true").unwrap(), "missing {}; on screen: {:?}", "text:said:show true", app.screen().texts());
}
