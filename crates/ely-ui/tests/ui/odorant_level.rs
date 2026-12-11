//! 2408 OdorantLevel: generated from compose; renders and answers its checks.

use ely_energy::{odorant_level};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(odorant_level().level(0.12).rate(16.0))))
}

#[test]
fn odorant_level_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Low odorant Refill needed/i").unwrap(), "missing {}; on screen: {:?}", "label:/Low odorant Refill needed/i", app.screen().texts());
}
