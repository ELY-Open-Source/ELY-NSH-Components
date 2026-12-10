//! 1070 RecentActivity: generated from compose; renders and answers its checks.

use ely_saas::{recent_activity};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(recent_activity().actors(vec!["Ana".into()]).actions(vec!["created a report".into()]).kinds(vec![0]).times(vec!["2m".into()]).on_all(move || said.set("all".into()))))
}

#[test]
fn recent_activity_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:View full audit log").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:all").unwrap(), "missing {}; on screen: {:?}", "text:said:all", app.screen().texts());
}
