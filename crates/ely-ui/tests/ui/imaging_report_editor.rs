//! 0884 ImagingReportEditor: generated from compose; renders and answers its checks.

use ely_medical::{imaging_report_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(imaging_report_editor().templates(vec!["Chest".into()]).bodies(vec!["FINDINGS:".into()]).phrases(vec!["No pneumothorax.".into()]).on_finalise(move |t: &String| { said.set(format!("final {}", t.len()).into()) })))
}

#[test]
fn imaging_report_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NO PNEUMOTHORAX.").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:FINALISE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:final 26").unwrap(), "missing {}; on screen: {:?}", "text:said:final 26", app.screen().texts());
}
