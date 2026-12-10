//! 1750 LineStatus: generated from compose; renders and answers its checks.

use ely_travel::{line_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(line_status().lines(vec!["Central".into()]).states(vec![2]).on_report(move || said.set("report".into())))))
}

#[test]
fn line_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SEVERE DELAYS").unwrap(), "missing {}; on screen: {:?}", "text:SEVERE DELAYS", app.screen().texts());
    app.press("text:REPORT A DISRUPTION").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:report").unwrap(), "missing {}; on screen: {:?}", "text:said:report", app.screen().texts());
}
