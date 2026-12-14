//! 0479 SpendingSummary: generated from compose; renders and answers its checks.

use ely_nsh_banking::{spending_summary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(spending_summary().spent(vec![100.0, 1500.0, 9000.0]).budgets(vec![200.0, 2000.0, 24000.0]).daily(vec![10.0, 20.0]).currency("USD")))
}

#[test]
fn spending_summary_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Total spent 1500.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Total spent 1500.00 USD", app.screen().texts());
    app.press("text:WEEK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:Total spent 100.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Total spent 100.00 USD", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SS_BUDGET".into(), "QV0S0".into()), ("SS_DAILY".into(), "QV1S0".into()), ("SS_PERIOD".into(), "QV2S0".into()), ("SS_PERIODS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("SS_SPENT".into(), "QV4S0".into()), ("SS_TITLE".into(), "QV5S0".into()), ("SS_USED".into(), "QV6S0 {value}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(spending_summary().spent(vec![100.0, 1500.0, 9000.0]).budgets(vec![200.0, 2000.0, 24000.0]).daily(vec![10.0, 20.0]).currency("USD")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(spending_summary().spent(vec![100.0, 1500.0, 9000.0]).budgets(vec![200.0, 2000.0, 24000.0]).daily(vec![10.0, 20.0]).currency("USD")))
}

#[test]
fn spending_summary_overrides_copy() {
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
