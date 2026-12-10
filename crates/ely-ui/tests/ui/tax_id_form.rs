//! 1116 TaxIdForm: generated from compose; renders and answers its checks.

use ely_saas::{tax_id_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(tax_id_form().countries(vec!["Norway".into()]).masks(vec!["NO#########MVA".into()]).on_save(move |_e: &ely_saas::TaxIdFormEvent| said.set("save".into())))))
}

#[test]
fn tax_id_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NO#########MVA").unwrap(), "missing {}; on screen: {:?}", "text:NO#########MVA", app.screen().texts());
    app.press("text:SAVE TAX ID").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save").unwrap(), "missing {}; on screen: {:?}", "text:said:save", app.screen().texts());
}
