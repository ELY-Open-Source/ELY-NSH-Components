//! 1186 CoverageReport: generated from compose; renders and answers its checks.

use ely_devtools::{coverage_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(coverage_report().files(vec!["src".into(), "lib.rs".into()]).depths(vec![0, 1]).lines(vec![200.0, 200.0]).covered(vec![150.0, 150.0]).base(70.0).on_open(move |i: &u32| said.set(format!("file {i}").into())))))
}

#[test]
fn coverage_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:75.0%").unwrap(), "missing {}; on screen: {:?}", "text:75.0%", app.screen().texts());
    app.press("text:LIB.RS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:file 1").unwrap(), "missing {}; on screen: {:?}", "text:said:file 1", app.screen().texts());
}
