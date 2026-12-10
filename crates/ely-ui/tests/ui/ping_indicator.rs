//! 2137 PingIndicator: generated from compose; renders and answers its checks.

use ely_game::{ping_indicator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ping_indicator().ms(32).loss(0.5))))
}

#[test]
fn ping_indicator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:32").unwrap(), "missing {}; on screen: {:?}", "text:32", app.screen().texts());
    assert!(app.screen().matches("label:/Connection quality/").unwrap(), "missing {}; on screen: {:?}", "label:/Connection quality/", app.screen().texts());
}
