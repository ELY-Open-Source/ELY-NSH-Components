//! 2385 EnergyAudit: generated from compose; renders and answers its checks.

use ely_energy::{energy_audit};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(energy_audit().fixes(vec!["Seal the attic".into()]).savings(vec!["$140 a year".into()]).on_book(move || said.set("book".into())))))
}

#[test]
fn energy_audit_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Seal the attic$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Seal the attic$/i", app.screen().texts());
    app.press("text:BOOK ASSESSMENT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:book").unwrap(), "missing {}; on screen: {:?}", "text:said:book", app.screen().texts());
}
