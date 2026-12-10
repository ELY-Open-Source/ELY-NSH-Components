//! 1077 ReportBuilder: generated from compose; renders and answers its checks.

use ely_saas::{report_builder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(report_builder().fields(vec!["Plan".into()]).metrics(vec!["MRR".into(), "Seats".into()]).on_save(move |_e: &ely_saas::ReportBuilderEvent| said.set("save".into())))))
}

#[test]
fn report_builder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save").unwrap(), "missing {}; on screen: {:?}", "text:said:save", app.screen().texts());
}
