//! 0837 DoctorSearch: generated from compose; renders and answers its checks.

use ely_medical::{doctor_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(doctor_search().doctors(vec!["Dr. Eva Lund".into(), "Dr. Nils Berg".into()]).details(vec!["Cardiology".into(), "Dermatology".into()]).specialties(vec!["Cardiology".into(), "Dermatology".into()])))
}

#[test]
fn doctor_search_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:DR. NILS BERG").unwrap(), "missing {}; on screen: {:?}", "text:DR. NILS BERG", app.screen().texts());
    app.press("text:CARDIOLOGY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:DR. NILS BERG").unwrap(), "still shows {}; on screen: {:?}", "text:DR. NILS BERG", app.screen().texts());
}
