//! 1140 HelpCenterWidget: generated from compose; renders and answers its checks.

use ely_saas::{help_center_widget};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(help_center_widget().articles(vec!["Add a seat".into(), "Export data".into()]).summaries(vec!["Billing".into(), "Settings".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn help_center_widget_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:HELP").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:EXPORT DATA").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
