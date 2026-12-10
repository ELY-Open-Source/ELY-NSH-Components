//! 0569 LoanDocumentChecklist: generated from compose; renders and answers its checks.

use ely_banking::{loan_document_checklist};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(loan_document_checklist().states(vec![2, 0]).on_upload(move |i: &u32| said.set(format!("upload {i}").into())))))
}

#[test]
fn loan_document_checklist_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:UPLOAD DOCUMENT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:upload 0").unwrap(), "missing {}; on screen: {:?}", "text:said:upload 0", app.screen().texts());
}
