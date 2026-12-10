//! 1131 DataImportWizard: generated from compose; renders and answers its checks.

use ely_saas::{data_import_wizard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(data_import_wizard().file("people.csv").columns(vec!["Email".into()]).fields(vec!["Email".into(), "Name".into()]).rows(10).skipped(vec!["Row 4: no email".into()]))))
}

#[test]
fn data_import_wizard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:people.csv").unwrap(), "missing {}; on screen: {:?}", "text:people.csv", app.screen().texts());
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:EMAIL").unwrap(), "missing {}; on screen: {:?}", "text:EMAIL", app.screen().texts());
}
