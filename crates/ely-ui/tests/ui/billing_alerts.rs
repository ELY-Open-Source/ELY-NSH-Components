//! 1118 BillingAlerts: generated from compose; renders and answers its checks.

use ely_nsh_saas::{billing_alerts};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(billing_alerts().budget(2000.0).currency("USD").channels(vec!["Email".into(), "Slack".into()]).on_save(move |e: &ely_nsh_saas::BillingAlertsEvent| { let ely_nsh_saas::BillingAlertsEvent::Save(_, c, _) = e; said.set(format!("via {c:?}").into()) }))))
}

#[test]
fn billing_alerts_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Slack").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE ALERTS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:via [\"Slack\"]").unwrap(), "missing {}; on screen: {:?}", "text:said:via [\"Slack\"]", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BL_ADD".into(), "QV0S0".into()), ("BL_AT".into(), "QV1S0".into()), ("BL_BUDGET".into(), "QV2S0 {amount}".into()), ("BL_EMAIL".into(), "QV3S0".into()), ("BL_MARKS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4".into()), ("BL_REMOVE".into(), "QV5S0 {tag}".into()), ("BL_SAVE".into(), "QV6S0".into()), ("BL_TO".into(), "QV7S0".into()), ("BL_VIA".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(billing_alerts().budget(2000.0).currency("USD").channels(vec!["Email".into(), "Slack".into()]).on_save(move |e: &ely_nsh_saas::BillingAlertsEvent| { let ely_nsh_saas::BillingAlertsEvent::Save(_, c, _) = e; said.set(format!("via {c:?}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(billing_alerts().budget(2000.0).currency("USD").channels(vec!["Email".into(), "Slack".into()]).on_save(move |e: &ely_nsh_saas::BillingAlertsEvent| { let ely_nsh_saas::BillingAlertsEvent::Save(_, c, _) = e; said.set(format!("via {c:?}").into()) }))))
}

#[test]
fn billing_alerts_overrides_copy() {
    let pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
