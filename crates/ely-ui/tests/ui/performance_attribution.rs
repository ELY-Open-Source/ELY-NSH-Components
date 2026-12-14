//! 0415 PerformanceAttribution: generated from compose; renders and answers its checks.

use ely_nsh_finance::{performance_attribution};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(performance_attribution().sectors(vec!["TECH".into()]).effects(vec![vec![12.0, 30.0, -2.0]]).total("+40 BP")))
}

#[test]
fn performance_attribution_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:+40 BP").unwrap(), "missing {}; on screen: {:?}", "text:+40 BP", app.screen().texts());
    assert!(app.screen().matches("text:TECH").unwrap(), "missing {}; on screen: {:?}", "text:TECH", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PA_EFFECT".into(), "QV0S0".into()), ("PA_EFFECTS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("PA_SECTOR".into(), "QV2S0".into()), ("PA_TITLE".into(), "QV3S0".into()), ("PA_TOTAL".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(performance_attribution().sectors(vec!["TECH".into()]).effects(vec![vec![12.0, 30.0, -2.0]]).total("+40 BP")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(performance_attribution().sectors(vec!["TECH".into()]).effects(vec![vec![12.0, 30.0, -2.0]]).total("+40 BP")))
}

#[test]
fn performance_attribution_overrides_copy() {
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
