//! 2631 ApiKeyScopes: generated from compose; renders and answers its checks.

use ely_ai::{api_key_scopes};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(api_key_scopes().key("sk-…4f2a").scopes(vec!["read".into(), "write".into()]).granted(vec!["read".into()]).expires("2027-03-01"))))
}

#[test]
fn api_key_scopes_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:sk-…4f2a").unwrap(), "missing {}; on screen: {:?}", "text:sk-…4f2a", app.screen().texts());
}
