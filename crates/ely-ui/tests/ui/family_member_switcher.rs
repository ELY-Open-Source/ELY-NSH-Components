//! 0819 FamilyMemberSwitcher: generated from compose; renders and answers its checks.

use ely_medical::{family_member_switcher};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(family_member_switcher().names(vec!["Ingrid".into(), "Ola".into()]).relations(vec!["Me".into(), "Son".into()])))
}

#[test]
fn family_member_switcher_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:INGRID").unwrap(), "missing {}; on screen: {:?}", "text:INGRID", app.screen().texts());
}
