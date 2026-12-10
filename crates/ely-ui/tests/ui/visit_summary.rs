//! 0821 VisitSummary: generated from compose; renders and answers its checks.

use ely_medical::{visit_summary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(visit_summary().clinician("DR. LUND").date("MAR 2").details(vec!["Cough".into()]).note("Rest and fluids.").on_download(move || said.set("download".into()))))
}

#[test]
fn visit_summary_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Cough").unwrap(), "missing {}; on screen: {:?}", "text:Cough", app.screen().texts());
    app.press("text:DOWNLOAD PDF").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:download").unwrap(), "missing {}; on screen: {:?}", "text:said:download", app.screen().texts());
}
