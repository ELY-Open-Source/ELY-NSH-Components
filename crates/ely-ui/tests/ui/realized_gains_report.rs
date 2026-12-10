//! 0412 RealizedGainsReport: generated from compose; renders and answers its checks.

use ely_finance::{realized_gains_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(realized_gains_report().years(vec!["2025".into()]).totals(vec!["1,200".into(), "3,400".into(), "4,600".into()]).on_export(move || said.set("export".into()))))
}

#[test]
fn realized_gains_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:4,600").unwrap(), "missing {}; on screen: {:?}", "text:4,600", app.screen().texts());
    app.press("text:EXPORT CSV").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:export").unwrap(), "missing {}; on screen: {:?}", "text:said:export", app.screen().texts());
}
