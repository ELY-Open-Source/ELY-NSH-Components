//! 0405 CostBasisPanel: generated from compose; renders and answers its checks.

use ely_finance::{cost_basis_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cost_basis_panel().cost(150.0).last(189.0).qty(10.0).on_method(move |i: &u32| said.set(format!("method {i}").into()))))
}

#[test]
fn cost_basis_panel_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1500.00").unwrap(), "missing {}; on screen: {:?}", "text:1500.00", app.screen().texts());
    assert!(app.screen().matches("text:390.00").unwrap(), "missing {}; on screen: {:?}", "text:390.00", app.screen().texts());
}
