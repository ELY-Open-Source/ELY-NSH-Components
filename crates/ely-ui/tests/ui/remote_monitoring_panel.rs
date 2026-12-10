//! 0926 RemoteMonitoringPanel: generated from compose; renders and answers its checks.

use ely_medical::{remote_monitoring_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(remote_monitoring_panel().patients(vec!["Ola Berg".into(), "Kari Lie".into()]).statuses(vec![0, 2]).latest(vec![vec!["68".into()], vec!["118".into()]])))
}

#[test]
fn remote_monitoring_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:68").unwrap(), "missing {}; on screen: {:?}", "text:68", app.screen().texts());
    app.press("text:NEEDS ATTENTION").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:68").unwrap(), "still shows {}; on screen: {:?}", "text:68", app.screen().texts());
}
