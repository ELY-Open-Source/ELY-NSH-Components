//! 1093 SsoConfiguration: generated from compose; renders and answers its checks.

use ely_saas::{sso_configuration};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(sso_configuration().providers(vec!["Okta".into()]).callback("https://nord.io/sso/acs").on_test(move || said.set("test".into())))))
}

#[test]
fn sso_configuration_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TEST SSO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:test").unwrap(), "missing {}; on screen: {:?}", "text:said:test", app.screen().texts());
}
