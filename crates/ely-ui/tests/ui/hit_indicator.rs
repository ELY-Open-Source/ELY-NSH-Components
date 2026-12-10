//! 2080 HitIndicator: generated from compose; renders and answers its checks.

use ely_game::{hit_indicator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hit_indicator().sides(vec![0.0, 0.0, 0.9]))))
}

#[test]
fn hit_indicator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Incoming damage direction").unwrap(), "missing {}; on screen: {:?}", "label:Incoming damage direction", app.screen().texts());
    assert!(app.screen().matches("text:/Right/i").unwrap(), "missing {}; on screen: {:?}", "text:/Right/i", app.screen().texts());
}
