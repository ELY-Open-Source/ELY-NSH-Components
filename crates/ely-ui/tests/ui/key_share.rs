//! 1715 KeyShare: generated from compose; renders and answers its checks.

use ely_car::{key_share};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(key_share().variant(ely_car::KeyShareVariant::Inline))))
}

#[test]
fn key_share_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SHARE DIGITAL KEY").unwrap(), "missing {}; on screen: {:?}", "text:SHARE DIGITAL KEY", app.screen().texts());
}
