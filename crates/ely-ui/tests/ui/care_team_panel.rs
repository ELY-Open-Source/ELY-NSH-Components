//! 0873 CareTeamPanel: generated from compose; renders and answers its checks.

use ely_medical::{care_team_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(care_team_panel().names(vec!["Dr. Lund".into()]).roles(vec!["Attending".into()]).statuses(vec![0]).on_message(move || said.set("message".into()))))
}

#[test]
fn care_team_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Attending").unwrap(), "missing {}; on screen: {:?}", "text:Attending", app.screen().texts());
    app.press("text:MESSAGE TEAM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:message").unwrap(), "missing {}; on screen: {:?}", "text:said:message", app.screen().texts());
}
