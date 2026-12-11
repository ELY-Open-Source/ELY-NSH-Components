//! 2364 RecCertificates: generated from compose; renders and answers its checks.

use ely_energy::{rec_certificates};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rec_certificates().held(1200.0).batches(vec!["WND-2025-A".into()]).on_retire(move |v: &Vec<String>| said.set(format!("retire {}", v.len()).into())))))
}

#[test]
fn rec_certificates_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/^WND-2025-A$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:RETIRE SELECTED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:retire 1").unwrap(), "missing {}; on screen: {:?}", "text:said:retire 1", app.screen().texts());
}
