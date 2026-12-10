//! 0568 CoBorrowerForm: generated from compose; renders and answers its checks.

use ely_banking::{co_borrower_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    view().child(co_borrower_form()).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn co_borrower_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:RELATIONSHIP").unwrap(), "missing {}; on screen: {:?}", "text:RELATIONSHIP", app.screen().texts());
    assert!(app.screen().matches("text:EMAIL ADDRESS").unwrap(), "missing {}; on screen: {:?}", "text:EMAIL ADDRESS", app.screen().texts());
}
