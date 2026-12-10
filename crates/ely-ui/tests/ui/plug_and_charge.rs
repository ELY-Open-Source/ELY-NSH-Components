//! 1706 PlugAndCharge: generated from compose; renders and answers its checks.

use ely_car::{plug_and_charge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(plug_and_charge().on_manage(move || said.set("manage".into())))))
}

#[test]
fn plug_and_charge_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MANAGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:manage").unwrap(), "missing {}; on screen: {:?}", "text:said:manage", app.screen().texts());
}
