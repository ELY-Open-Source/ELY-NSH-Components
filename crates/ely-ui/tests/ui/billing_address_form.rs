//! 1109 BillingAddressForm: generated from compose; renders and answers its checks.

use ely_saas::{billing_address_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(billing_address_form().value(vec!["Strandkaien 3".into()]).on_save(move |_e: &ely_saas::BillingAddressFormEvent| said.set("save".into())))))
}

#[test]
fn billing_address_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE DETAILS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save").unwrap(), "missing {}; on screen: {:?}", "text:said:save", app.screen().texts());
}
