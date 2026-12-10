//! 1069 UsageQuotaBar: generated from compose; renders and answers its checks.

use ely_saas::{usage_quota_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(usage_quota_bar().resources(vec!["Seats".into()]).used(vec![9.0]).limits(vec![10.0]).units(vec!["seats".into()]).on_upgrade(move || said.set("upgrade".into()))))
}

#[test]
fn usage_quota_bar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:One or more quotas are above 80%.").unwrap(), "missing {}; on screen: {:?}", "text:One or more quotas are above 80%.", app.screen().texts());
    app.press("text:UPGRADE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:upgrade").unwrap(), "missing {}; on screen: {:?}", "text:said:upgrade", app.screen().texts());
}
