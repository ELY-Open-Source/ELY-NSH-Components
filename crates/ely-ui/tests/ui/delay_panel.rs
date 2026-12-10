//! 1351 DelayPanel: generated from compose; renders and answers its checks.

use ely_audio::{delay_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(delay_panel().notes(vec!["1/4".into(), "1/8".into()]).tempo(120.0).feedback(0.4).mix(0.3).on_ping_pong(move |v: &bool| said.set(format!("pp {v}").into())))))
}

#[test]
fn delay_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PING-PONG").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pp true").unwrap(), "missing {}; on screen: {:?}", "text:said:pp true", app.screen().texts());
}
