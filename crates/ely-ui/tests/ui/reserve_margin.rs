//! 2310 ReserveMargin: generated from compose; renders and answers its checks.

use ely_energy::{reserve_margin};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(reserve_margin().reserve(420.0).required(600.0))))
}

#[test]
fn reserve_margin_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Reserve status Shortfall/i").unwrap(), "missing {}; on screen: {:?}", "label:/Reserve status Shortfall/i", app.screen().texts());
}
