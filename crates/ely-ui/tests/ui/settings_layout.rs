//! 1121 SettingsLayout: generated from compose; renders and answers its checks.

use ely_saas::{settings_layout};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(settings_layout().sections(vec!["Workspace".into(), "Account".into()]).items(vec!["General".into(), "Billing".into(), "Profile".into()]).members(vec![0, 0, 1]).hints(vec!["Name".into(), "Plan and invoices".into(), "You".into()]).on_navigate(move |i: &u32| said.set(format!("page {i}").into()))))
}

#[test]
fn settings_layout_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^billing$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Plan and invoices").unwrap(), "missing {}; on screen: {:?}", "text:Plan and invoices", app.screen().texts());
    assert!(app.screen().matches("text:said:page 1").unwrap(), "missing {}; on screen: {:?}", "text:said:page 1", app.screen().texts());
}
