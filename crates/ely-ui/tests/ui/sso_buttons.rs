//! 1046 SsoButtons: generated from compose; renders and answers its checks.

use ely_saas::{sso_buttons};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sso_buttons().providers(vec!["Google".into(), "GitHub".into()]).on_provider(move |i: &u32| said.set(format!("sso {i}").into()))))
}

#[test]
fn sso_buttons_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:GITHUB").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sso 1").unwrap(), "missing {}; on screen: {:?}", "text:said:sso 1", app.screen().texts());
}
