//! 2027 CollabInvite: generated from compose; renders and answers its checks.

use ely_media::{collab_invite};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(collab_invite().names(vec!["Ana".into()]).roles(vec!["Editor".into()]))))
}

#[test]
fn collab_invite_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:INVITE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:INVITE COLLABORATOR").unwrap(), "missing {}; on screen: {:?}", "text:INVITE COLLABORATOR", app.screen().texts());
}
