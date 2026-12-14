//! 0487 InterestEarnedCard: generated from compose; renders and answers its checks.

use ely_nsh_banking::{interest_earned_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(interest_earned_card().total(12.5).currency("USD").terms(vec!["4.10%".into()])))
}

#[test]
fn interest_earned_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Year to date 12.50 USD").unwrap(), "missing {}; on screen: {:?}", "label:Year to date 12.50 USD", app.screen().texts());
    assert!(app.screen().matches("text:4.10%").unwrap(), "missing {}; on screen: {:?}", "text:4.10%", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IE_CHART".into(), "QV0S0".into()), ("IE_SERIES".into(), "QV1S0".into()), ("IE_TERMS".into(), "QV2S0".into()), ("IE_TERM_NAMES".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("IE_TITLE".into(), "QV4S0".into()), ("IE_YEAR".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(interest_earned_card().total(12.5).currency("USD").terms(vec!["4.10%".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(interest_earned_card().total(12.5).currency("USD").terms(vec!["4.10%".into()])))
}

#[test]
fn interest_earned_card_overrides_copy() {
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
