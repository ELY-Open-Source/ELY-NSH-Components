//! 1092 ScimProvisioning: generated from compose; renders and answers its checks.

use ely_saas::{scim_provisioning};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(scim_provisioning().endpoint("https://api.nord.io/scim/v2").token("tok").lines(vec!["INFO: synced 4 users".into()]).on_rotate(move || said.set("rotate".into())))))
}

#[test]
fn scim_provisioning_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ROTATE TOKEN").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:ROTATE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:rotate").unwrap(), "missing {}; on screen: {:?}", "text:said:rotate", app.screen().texts());
}
