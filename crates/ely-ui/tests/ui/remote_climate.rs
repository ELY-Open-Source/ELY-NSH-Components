//! 1712 RemoteClimate: generated from compose; renders and answers its checks.

use ely_car::{remote_climate};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(remote_climate().celsius(21.0).on_change(move |v: &bool| said.set(format!("climate {v}").into())))))
}

#[test]
fn remote_climate_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Cabin climate/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:climate true").unwrap(), "missing {}; on screen: {:?}", "text:said:climate true", app.screen().texts());
}
