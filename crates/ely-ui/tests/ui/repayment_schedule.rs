//! 0557 RepaymentSchedule: generated from compose; renders and answers its checks.

use ely_nsh_banking::{repayment_schedule};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(repayment_schedule().principal(1200.0).rate(0.0).months(12)))
}

#[test]
fn repayment_schedule_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Monthly payment 100.00").unwrap(), "missing {}; on screen: {:?}", "label:Monthly payment 100.00", app.screen().texts());
    assert!(app.screen().matches("text:1200.00").unwrap(), "missing {}; on screen: {:?}", "text:1200.00", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RE_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("RE_MONTH".into(), "QV1S0 {n}".into()), ("RE_PAYMENT".into(), "QV2S0".into()), ("RE_TABLE".into(), "QV3S0".into()), ("RE_TITLE".into(), "QV4S0".into()), ("RE_YEAR".into(), "QV5S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(repayment_schedule().principal(1200.0).rate(0.0).months(12)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(repayment_schedule().principal(1200.0).rate(0.0).months(12)))
}

#[test]
fn repayment_schedule_overrides_copy() {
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
