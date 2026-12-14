//! 0399 PortfolioSummary: generated from compose; renders and answers its checks.

use ely_nsh_finance::{portfolio_summary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(portfolio_summary().value("248,310.22").change("+1.4%").figures(vec!["12,400".into()])))
}

#[test]
fn portfolio_summary_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:248,310.22").unwrap(), "missing {}; on screen: {:?}", "text:248,310.22", app.screen().texts());
    assert!(app.screen().matches("text:12,400").unwrap(), "missing {}; on screen: {:?}", "text:12,400", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PS_DOWN".into(), "QV0S0 {delta}".into()), ("PS_FIGURES".into(), "QV1S0".into()), ("PS_FIGURE_NAMES".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("PS_PERIOD".into(), "QV3S0".into()), ("PS_UP".into(), "QV4S0 {delta}".into()), ("PS_VALUE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(portfolio_summary().value("248,310.22").change("+1.4%").figures(vec!["12,400".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(portfolio_summary().value("248,310.22").change("+1.4%").figures(vec!["12,400".into()])))
}

#[test]
fn portfolio_summary_overrides_copy() {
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
