//! 1253 QuotaUsage: generated from compose; renders and answers its checks.

use ely_devtools::{quota_usage};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(quota_usage().names(vec!["vCPUs".into(), "IPs".into()]).used(vec![10.0, 9.0]).limits(vec![100.0, 10.0]).on_request(move |i: &u32| said.set(format!("ask {i}").into())))))
}

#[test]
fn quota_usage_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:REQUEST INCREASE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ask 1").unwrap(), "missing {}; on screen: {:?}", "text:said:ask 1", app.screen().texts());
}
