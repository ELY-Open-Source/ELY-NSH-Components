//! 0567 PreApprovalBadge: generated from compose; renders and answers its checks.

use ely_nsh_banking::{pre_approval_badge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pre_approval_badge().amount("$350,000").expires(0.0)))
}

#[test]
fn pre_approval_badge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PRE-APPROVED").unwrap(), "missing {}; on screen: {:?}", "text:PRE-APPROVED", app.screen().texts());
    assert!(app.screen().matches("text:$350,000").unwrap(), "missing {}; on screen: {:?}", "text:$350,000", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PA_LAPSED".into(), "QV0S0".into()), ("PA_LAPSES".into(), "QV1S0".into()), ("PA_STAMP".into(), "QV2S0".into()), ("PA_UNITS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("PA_UP_TO".into(), "QV4S0".into()), ("PA_WHAT".into(), "QV5S0".into()), ("PA_WHAT_BODY".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pre_approval_badge().amount("$350,000").expires(0.0)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pre_approval_badge().amount("$350,000").expires(0.0)))
}

#[test]
fn pre_approval_badge_overrides_copy() {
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
