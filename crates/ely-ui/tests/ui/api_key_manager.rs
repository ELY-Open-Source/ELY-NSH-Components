//! 1097 ApiKeyManager: generated from compose; renders and answers its checks.

use ely_saas::{api_key_manager};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(api_key_manager().names(vec!["CI".into()]).prefixes(vec!["ely_live_8f".into()]).fresh("ely_live_8f2c91").on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn api_key_manager_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ely_live_8f2c91").unwrap(), "missing {}; on screen: {:?}", "text:ely_live_8f2c91", app.screen().texts());
    app.press("text:CI").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
