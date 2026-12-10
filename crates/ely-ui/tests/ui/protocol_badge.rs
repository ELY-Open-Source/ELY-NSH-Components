//! 1606 ProtocolBadge: generated from compose; renders and answers its checks.

use ely_home::{protocol_badge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(protocol_badge().protocol(1))))
}

#[test]
fn protocol_badge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Z-WAVE").unwrap(), "missing {}; on screen: {:?}", "text:Z-WAVE", app.screen().texts());
}
