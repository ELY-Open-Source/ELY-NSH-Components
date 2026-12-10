//! 1086 PermissionMatrix: generated from compose; renders and answers its checks.

use ely_saas::{permission_matrix};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(permission_matrix().roles(vec!["Admin".into(), "Member".into()]).permissions(vec!["Billing".into()]).grants(vec![vec![0]]).on_toggle(move |e: &ely_saas::PermissionMatrixEvent| { let ely_saas::PermissionMatrixEvent::Toggle(p, r, on) = e; said.set(format!("{p} {r} {on}").into()) })))
}

#[test]
fn permission_matrix_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Billing").unwrap(), "missing {}; on screen: {:?}", "text:Billing", app.screen().texts());
    app.press("text:BILLING FOR MEMBER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:0 1 true").unwrap(), "missing {}; on screen: {:?}", "text:said:0 1 true", app.screen().texts());
}
