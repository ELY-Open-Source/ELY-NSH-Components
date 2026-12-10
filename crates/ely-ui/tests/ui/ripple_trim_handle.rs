//! 1393 RippleTrimHandle: generated from compose; renders and answers its checks.

use ely_video::{ripple_trim_handle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ripple_trim_handle().outgoing("Pier wide").incoming("Gull close").frames(-6.0).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn ripple_trim_handle_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Pier wide").unwrap(), "missing {}; on screen: {:?}", "text:Pier wide", app.screen().texts());
    app.press("text:SLIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mode 2").unwrap(), "missing {}; on screen: {:?}", "text:said:mode 2", app.screen().texts());
}
