//! 1117 SpendLimitConfig: generated from compose; renders and answers its checks.

use ely_saas::{spend_limit_config};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(spend_limit_config().spent(250.0).max(5000.0).currency("USD").on_save(move |e: &ely_saas::SpendLimitConfigEvent| { let ely_saas::SpendLimitConfigEvent::Save(_, _, a) = e; said.set(format!("save {a}").into()) }))))
}

#[test]
fn spend_limit_config_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PAUSE USAGE").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE LIMIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 1").unwrap(), "missing {}; on screen: {:?}", "text:said:save 1", app.screen().texts());
}
