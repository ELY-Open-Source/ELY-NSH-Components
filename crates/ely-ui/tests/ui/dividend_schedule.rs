//! 0406 DividendSchedule: generated from compose; renders and answers its checks.

use ely_nsh_finance::{dividend_schedule};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dividend_schedule().events(vec!["AAPL $24.00".into()]).dates(vec!["MAY 16".into()]).total("$412").on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn dividend_schedule_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:AAPL $24.00").unwrap(), "missing {}; on screen: {:?}", "text:AAPL $24.00", app.screen().texts());
    app.press("text:AAPL $24.00").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DS_NEXT".into(), "QV0S0".into()), ("DS_PAID".into(), "QV1S0".into()), ("DS_TITLE".into(), "QV2S0".into()), ("DS_TODAY".into(), "QV3S0".into()), ("DS_UNITS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dividend_schedule().events(vec!["AAPL $24.00".into()]).dates(vec!["MAY 16".into()]).total("$412").on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dividend_schedule().events(vec!["AAPL $24.00".into()]).dates(vec!["MAY 16".into()]).total("$412").on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn dividend_schedule_overrides_copy() {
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
