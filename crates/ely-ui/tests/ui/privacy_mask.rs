//! 1553 PrivacyMask: generated from compose; renders and answers its checks.

use ely_home::{privacy_mask};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(privacy_mask().on_change(move |v: &bool| said.set(format!("mask {v}").into())))))
}

#[test]
fn privacy_mask_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Privacy mask/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mask true").unwrap(), "missing {}; on screen: {:?}", "text:said:mask true", app.screen().texts());
}
