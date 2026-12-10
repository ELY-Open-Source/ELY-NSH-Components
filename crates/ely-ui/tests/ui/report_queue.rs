//! 1908 ReportQueue: generated from compose; renders and answers its checks.

use ely_social::{report_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(report_queue().items(vec!["Post 12".into()]).reasons(vec!["Spam".into()]).reporters(vec!["Ola".into()]).times(vec!["1 h".into()]))))
}

#[test]
fn report_queue_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Post 12").unwrap(), "missing {}; on screen: {:?}", "text:Post 12", app.screen().texts());
    assert!(app.screen().matches("text:Select a report to review.").unwrap(), "missing {}; on screen: {:?}", "text:Select a report to review.", app.screen().texts());
}
