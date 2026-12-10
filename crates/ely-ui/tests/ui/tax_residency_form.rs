//! 0574 TaxResidencyForm: generated from compose; renders and answers its checks.

use ely_banking::{tax_residency_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tax_residency_form().countries(vec!["GERMANY".into()])))
}

#[test]
fn tax_residency_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:US TAX PERSON").unwrap(), "missing {}; on screen: {:?}", "text:US TAX PERSON", app.screen().texts());
    assert!(app.screen().matches("text:TAX COUNTRIES").unwrap(), "missing {}; on screen: {:?}", "text:TAX COUNTRIES", app.screen().texts());
}
