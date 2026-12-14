//! 0481 MonthlyCashflow: generated from compose; renders and answers its checks.

use ely_nsh_banking::{monthly_cashflow};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(monthly_cashflow().months(vec!["JAN".into()]).inflow(vec![500.0]).outflow(vec![200.0]).currency("USD")))
}

#[test]
fn monthly_cashflow_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:300.00 USD").unwrap(), "missing {}; on screen: {:?}", "text:300.00 USD", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MC_FIGURES".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("MC_SERIES".into(), "QV1S0 | QV1S1".into()), ("MC_TITLE".into(), "QV2S0".into()), ("MC_TOTALS".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(monthly_cashflow().months(vec!["JAN".into()]).inflow(vec![500.0]).outflow(vec![200.0]).currency("USD")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(monthly_cashflow().months(vec!["JAN".into()]).inflow(vec![500.0]).outflow(vec![200.0]).currency("USD")))
}

#[test]
fn monthly_cashflow_overrides_copy() {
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
