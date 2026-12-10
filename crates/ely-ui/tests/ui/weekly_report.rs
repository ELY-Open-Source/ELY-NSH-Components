//! 1038 WeeklyReport: generated from compose; renders and answers its checks.

use ely_education::{weekly_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(weekly_report().week("8–14 Dec").values(vec!["5 h 20 m".into()]).deltas(vec!["+40 m".into()]).on_share(move || said.set("share".into()))))
}

#[test]
fn weekly_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:8–14 DEC").unwrap(), "missing {}; on screen: {:?}", "text:8–14 DEC", app.screen().texts());
    app.press("text:SHARE REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:share").unwrap(), "missing {}; on screen: {:?}", "text:said:share", app.screen().texts());
}
