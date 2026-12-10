//! 2082 CooldownRing: generated from compose; renders and answers its checks.

use ely_game::{cooldown_ring};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(view().child(cooldown_ring().name("Dash").left(0.0).total(8.0)).child(cooldown_ring().name("Ward").left(3.0).total(8.0)))))
}

#[test]
fn cooldown_ring_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:DASH").unwrap(), "missing {}; on screen: {:?}", "text:DASH", app.screen().texts());
    assert!(app.screen().matches("text:READY").unwrap(), "missing {}; on screen: {:?}", "text:READY", app.screen().texts());
}
