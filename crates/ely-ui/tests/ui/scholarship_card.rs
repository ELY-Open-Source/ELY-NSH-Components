//! 1011 ScholarshipCard: generated from compose; renders and answers its checks.

use ely_nsh_education::{scholarship_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scholarship_card().name("STEM Futures").sponsor("Lund Trust").amount(5000.0).currency("USD").on_apply(move || said.set("apply".into()))))
}

#[test]
fn scholarship_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:APPLY NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:apply").unwrap(), "missing {}; on screen: {:?}", "text:said:apply", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SH_APPLY".into(), "QV0S0".into()), ("SH_AWARD".into(), "QV1S0".into()), ("SH_CLOSED".into(), "QV2S0".into()), ("SH_CLOSES".into(), "QV3S0".into()), ("SH_OPEN".into(), "QV4S0".into()), ("SH_RULES".into(), "QV5S0".into()), ("SH_UNITS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scholarship_card().name("STEM Futures").sponsor("Lund Trust").amount(5000.0).currency("USD").on_apply(move || said.set("apply".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scholarship_card().name("STEM Futures").sponsor("Lund Trust").amount(5000.0).currency("USD").on_apply(move || said.set("apply".into()))))
}

#[test]
fn scholarship_card_overrides_copy() {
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
