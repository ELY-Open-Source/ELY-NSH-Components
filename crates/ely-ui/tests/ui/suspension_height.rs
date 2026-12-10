//! 1684 SuspensionHeight: generated from compose; renders and answers its checks.

use ely_car::{suspension_height};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(suspension_height().height(2.0).clearance(165.0).on_auto(move |v: &bool| said.set(format!("auto {v}").into())))))
}

#[test]
fn suspension_height_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Auto lower/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:auto true").unwrap(), "missing {}; on screen: {:?}", "text:said:auto true", app.screen().texts());
}
