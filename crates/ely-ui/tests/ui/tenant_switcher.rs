//! 1157 TenantSwitcher: generated from compose; renders and answers its checks.

use ely_saas::{tenant_switcher};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tenant_switcher().tenants(vec!["Acme".into(), "Nord".into()]).roles(vec!["Owner".into(), "Member".into()]).current(0).on_switch(move |i: &u32| said.set(format!("to {i}").into()))))
}

#[test]
fn tenant_switcher_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ACME").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:/^NORD/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:to 1").unwrap(), "missing {}; on screen: {:?}", "text:said:to 1", app.screen().texts());
}
