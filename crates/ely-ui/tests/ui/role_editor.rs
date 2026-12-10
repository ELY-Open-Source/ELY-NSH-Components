//! 1085 RoleEditor: generated from compose; renders and answers its checks.

use ely_saas::{role_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(role_editor().name("Editor").permissions(vec!["Edit pages".into(), "Delete pages".into()]).granted(vec![0]).on_save(move |e: &ely_saas::RoleEditorEvent| { let ely_saas::RoleEditorEvent::Save(n, _, g) = e; said.set(format!("{n} {g:?}").into()) }))))
}

#[test]
fn role_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Delete pages").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE ROLE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:Editor [0, 1]").unwrap(), "missing {}; on screen: {:?}", "text:said:Editor [0, 1]", app.screen().texts());
}
