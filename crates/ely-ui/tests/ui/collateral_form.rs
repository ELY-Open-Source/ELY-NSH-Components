//! 0562 CollateralForm: generated from compose; renders and answers its checks.

use ely_banking::{collateral_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(collateral_form()))
}

#[test]
fn collateral_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Select asset type, description, and estimated value.").unwrap(), "missing {}; on screen: {:?}", "text:Select asset type, description, and estimated value.", app.screen().texts());
}
