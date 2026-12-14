//! 0540 PayoutSchedule: generated from compose; renders and answers its checks.

use ely_nsh_banking::{payout_schedule};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(payout_schedule().dates(vec!["APR 14".into()]).amounts(vec!["$1,204".into()]).on_cadence(move |i: &u32| said.set(format!("every {i}").into()))))
}

#[test]
fn payout_schedule_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$1,204").unwrap(), "missing {}; on screen: {:?}", "text:$1,204", app.screen().texts());
    app.press("text:MONTHLY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:every 2").unwrap(), "missing {}; on screen: {:?}", "text:said:every 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PO_CADENCE".into(), "QV0S0".into()), ("PO_CADENCES".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("PO_COMING".into(), "QV2S0".into()), ("PO_NEXT".into(), "QV3S0".into()), ("PO_NOW".into(), "QV4S0".into()), ("PO_SENT".into(), "QV5S0".into()), ("PO_TITLE".into(), "QV6S0".into()), ("PO_UNITS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(payout_schedule().dates(vec!["APR 14".into()]).amounts(vec!["$1,204".into()]).on_cadence(move |i: &u32| said.set(format!("every {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(payout_schedule().dates(vec!["APR 14".into()]).amounts(vec!["$1,204".into()]).on_cadence(move |i: &u32| said.set(format!("every {i}").into()))))
}

#[test]
fn payout_schedule_overrides_copy() {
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
