//! 1084 InviteMembersDialog: generated from compose; renders and answers its checks.

use ely_saas::{invite_members_dialog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(invite_members_dialog().open(true).seats(3).variant(ely_saas::InviteMembersDialogVariant::Inline).on_cancel(move || said.set("cancel".into()))))
}

#[test]
fn invite_members_dialog_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ROLE").unwrap(), "missing {}; on screen: {:?}", "text:ROLE", app.screen().texts());
}
