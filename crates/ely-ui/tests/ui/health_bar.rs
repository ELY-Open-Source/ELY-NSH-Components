//! 2071 HealthBar: generated from compose; renders and answers its checks.

use ely_game::{HealthBarVariant, health_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(view().child(health_bar().value(20.0).max(100.0)).child(health_bar().value(80.0).max(100.0).variant(HealthBarVariant::Mana)))))
}

#[test]
fn health_bar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Health").unwrap(), "missing {}; on screen: {:?}", "label:Health", app.screen().texts());
    assert!(app.screen().matches("label:Mana").unwrap(), "missing {}; on screen: {:?}", "label:Mana", app.screen().texts());
    assert!(app.screen().matches("text:Critical level").unwrap(), "missing {}; on screen: {:?}", "text:Critical level", app.screen().texts());
}
