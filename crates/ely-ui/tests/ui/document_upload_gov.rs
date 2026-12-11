//! 2416 DocumentUploadGov: generated from compose; renders and answers its checks.

use ely_gov::{document_upload_gov};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(document_upload_gov().needed(vec!["Passport copy".into(), "Lease".into()]).received(vec![0]).files(vec!["passport.pdf".into()]).sizes(vec![182000.0]))))
}

#[test]
fn document_upload_gov_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Passport copy$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Passport copy$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^passport.pdf$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^passport.pdf$/i", app.screen().texts());
    assert!(app.screen().matches("text:Required").unwrap(), "missing {}; on screen: {:?}", "text:Required", app.screen().texts());
}
