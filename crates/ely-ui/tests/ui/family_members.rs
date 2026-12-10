//! 1533 FamilyMembers: generated from compose; renders and answers its checks.

use ely_home::{family_members};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(family_members().names(vec!["Ana Ruiz".into()]).roles(vec!["Owner".into()]).on_invite(move || said.set("invite".into())))))
}

#[test]
fn family_members_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:INVITE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:invite").unwrap(), "missing {}; on screen: {:?}", "text:said:invite", app.screen().texts());
}
