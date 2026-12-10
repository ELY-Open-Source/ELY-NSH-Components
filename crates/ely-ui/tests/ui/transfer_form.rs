//! 0494 TransferForm: generated from compose; renders and answers its checks.

use ely_banking::{transfer_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transfer_form().accounts(vec!["CHECKING".into()]).payees(vec!["ANA".into()]).available(50.0)))
}

#[test]
fn transfer_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Select source and target.").unwrap(), "missing {}; on screen: {:?}", "text:Select source and target.", app.screen().texts());
}
