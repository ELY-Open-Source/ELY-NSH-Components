//! 1285 TransportBar: generated from compose; renders and answers its checks.

use ely_audio::{transport_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(transport_bar().position(128).tempo(120.0).on_click(move |v: &bool| said.set(format!("click {v}").into())))))
}

#[test]
fn transport_bar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CLICK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:click true").unwrap(), "missing {}; on screen: {:?}", "text:said:click true", app.screen().texts());
}
