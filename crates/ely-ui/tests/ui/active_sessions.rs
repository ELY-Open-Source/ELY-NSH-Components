//! 1956 ActiveSessions: generated from compose; renders and answers its checks.

use ely_social::{active_sessions};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(active_sessions().devices(vec!["Laptop".into()]).places(vec!["Oslo".into()]).times(vec!["Now".into()]))))
}

#[test]
fn active_sessions_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Oslo").unwrap(), "missing {}; on screen: {:?}", "text:Oslo", app.screen().texts());
    assert!(app.screen().matches("text:Select a session to inspect or sign out.").unwrap(), "missing {}; on screen: {:?}", "text:Select a session to inspect or sign out.", app.screen().texts());
}
