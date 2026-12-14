//! 0398 DcaPlanForm: generated from compose; renders and answers its checks.

use ely_nsh_finance::{dca_plan_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dca_plan_form().symbol("VOO").amount(100.0).on_submit(move |e: &ely_nsh_finance::DcaPlanFormEvent| { let ely_nsh_finance::DcaPlanFormEvent::Submit(a, f, _) = e; said.set(format!("plan {a} {f}").into()) })))
}

#[test]
fn dca_plan_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE PLAN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:plan 100 2").unwrap(), "missing {}; on screen: {:?}", "text:said:plan 100 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DP_AMOUNT".into(), "QV0S0".into()), ("DP_AMOUNT_NEEDED".into(), "QV1S0".into()), ("DP_FREQUENCIES".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("DP_FREQUENCY".into(), "QV3S0".into()), ("DP_KEYS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("DP_MONTHS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 | QV5S5 | QV5S6 | QV5S7 | QV5S8 | QV5S9 | QV5S10 | QV5S11".into()), ("DP_PROJECTION".into(), "QV6S0".into()), ("DP_SAVE".into(), "QV7S0".into()), ("DP_SERIES".into(), "QV8S0 | QV8S1".into()), ("DP_START".into(), "QV9S0".into()), ("DP_TITLE".into(), "QV10S0 {symbol}".into()), ("DP_UNIT".into(), "QV11S0".into()), ("DP_WEEKDAYS".into(), "QV12S0 | QV12S1 | QV12S2 | QV12S3 | QV12S4 | QV12S5 | QV12S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dca_plan_form().symbol("VOO").amount(100.0).on_submit(move |e: &ely_nsh_finance::DcaPlanFormEvent| { let ely_nsh_finance::DcaPlanFormEvent::Submit(a, f, _) = e; said.set(format!("plan {a} {f}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dca_plan_form().symbol("VOO").amount(100.0).on_submit(move |e: &ely_nsh_finance::DcaPlanFormEvent| { let ely_nsh_finance::DcaPlanFormEvent::Submit(a, f, _) = e; said.set(format!("plan {a} {f}").into()) })))
}

#[test]
fn dca_plan_form_overrides_copy() {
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
