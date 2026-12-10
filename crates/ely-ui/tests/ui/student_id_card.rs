//! 1022 StudentIdCard: generated from compose; renders and answers its checks.

use ely_education::{student_id_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(student_id_card().school("Fjord Academy").name("Lina Haddad").number("S0713").lit(true).on_wallet(move || said.set("wallet".into()))))
}

#[test]
fn student_id_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:S0713").unwrap(), "missing {}; on screen: {:?}", "text:S0713", app.screen().texts());
    app.press("text:ADD TO WALLET").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:wallet").unwrap(), "missing {}; on screen: {:?}", "text:said:wallet", app.screen().texts());
}
