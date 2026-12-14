//! 0563 DebtSummaryCard: generated from compose; renders and answers its checks.

use ely_nsh_banking::{debt_summary_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(debt_summary_card().total("$41,200").figures(vec!["$1,180".into()])))
}

#[test]
fn debt_summary_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$41,200").unwrap(), "missing {}; on screen: {:?}", "text:$41,200", app.screen().texts());
    assert!(app.screen().matches("text:$1,180").unwrap(), "missing {}; on screen: {:?}", "text:$1,180", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DS_DOWN".into(), "QV0S0 {delta}".into()), ("DS_FIGURES".into(), "QV1S0".into()), ("DS_FIGURE_NAMES".into(), "QV2S0 | QV2S1".into()), ("DS_KINDS".into(), "QV3S0".into()), ("DS_OWED".into(), "QV4S0".into()), ("DS_PERIOD".into(), "QV5S0".into()), ("DS_TOTAL".into(), "QV6S0".into()), ("DS_UP".into(), "QV7S0 {delta}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(debt_summary_card().total("$41,200").figures(vec!["$1,180".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(debt_summary_card().total("$41,200").figures(vec!["$1,180".into()])))
}

#[test]
fn debt_summary_card_overrides_copy() {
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
