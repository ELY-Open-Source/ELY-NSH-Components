//! 1727 ConnectivityStatus: generated from compose; renders and answers its checks.

use ely_car::{connectivity_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(connectivity_status().bars(4).connected(true).on_hotspot(move |v: &bool| said.set(format!("hotspot {v}").into())))))
}

#[test]
fn connectivity_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/In-car Wi-Fi/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:hotspot true").unwrap(), "missing {}; on screen: {:?}", "text:said:hotspot true", app.screen().texts());
}
