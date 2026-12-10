//! 0463 TaxDocumentsList: generated from compose; renders and answers its checks.

use ely_finance::{tax_documents_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tax_documents_list().years(vec!["2025".into()]).forms(vec!["1099-B".into()]).sizes(vec![120000.0]).dates(vec!["2026-02-14".into()])))
}

#[test]
fn tax_documents_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1099-B").unwrap(), "missing {}; on screen: {:?}", "text:1099-B", app.screen().texts());
}
