//! 0482 UpcomingBills: generated from compose; renders and answers its checks.

use ely_nsh_banking::{upcoming_bills};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(upcoming_bills().names(vec!["POWER".into()]).dues(vec!["APR 9".into()]).amounts(vec!["$80".into()]).on_pay(move |i: &u32| said.set(format!("pay {i}").into()))))
}

#[test]
fn upcoming_bills_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:APR 9").unwrap(), "missing {}; on screen: {:?}", "text:APR 9", app.screen().texts());
    app.press("text:PAY BILL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pay 0").unwrap(), "missing {}; on screen: {:?}", "text:said:pay 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("UB_NEXT".into(), "QV0S0".into()), ("UB_PAY".into(), "QV1S0".into()), ("UB_TITLE".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(upcoming_bills().names(vec!["POWER".into()]).dues(vec!["APR 9".into()]).amounts(vec!["$80".into()]).on_pay(move |i: &u32| said.set(format!("pay {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(upcoming_bills().names(vec!["POWER".into()]).dues(vec!["APR 9".into()]).amounts(vec!["$80".into()]).on_pay(move |i: &u32| said.set(format!("pay {i}").into()))))
}

#[test]
fn upcoming_bills_overrides_copy() {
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
