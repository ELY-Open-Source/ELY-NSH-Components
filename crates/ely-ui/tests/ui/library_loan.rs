//! 1020 LibraryLoan: generated from compose; renders and answers its checks.

use ely_education::{library_loan};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(library_loan().card("2900112345").rows(vec![vec!["Dune".into(), "12 Dec".into(), "1 of 3".into()]]).on_renew(move |i: &u32| said.set(format!("renew {i}").into()))))
}

#[test]
fn library_loan_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Dune").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:RENEW SELECTED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:renew 0").unwrap(), "missing {}; on screen: {:?}", "text:said:renew 0", app.screen().texts());
}
