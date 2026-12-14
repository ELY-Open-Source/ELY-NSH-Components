//! 0437 RiskDashboardHeader: generated from compose; renders and answers its checks.

use ely_nsh_finance::{risk_dashboard_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(risk_dashboard_header().figures(vec!["$1.2M".into()]).level(2).breached(true)))
}

#[test]
fn risk_dashboard_header_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$1.2M").unwrap(), "missing {}; on screen: {:?}", "text:$1.2M", app.screen().texts());
    assert!(app.screen().matches("label:Limits Breached").unwrap(), "missing {}; on screen: {:?}", "label:Limits Breached", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RD_BREACHED".into(), "QV0S0".into()), ("RD_FIGURES".into(), "QV1S0".into()), ("RD_FIGURE_NAMES".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4".into()), ("RD_LEVELS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("RD_LIMITS".into(), "QV4S0".into()), ("RD_TITLE".into(), "QV5S0".into()), ("RD_WITHIN".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(risk_dashboard_header().figures(vec!["$1.2M".into()]).level(2).breached(true)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(risk_dashboard_header().figures(vec!["$1.2M".into()]).level(2).breached(true)))
}

#[test]
fn risk_dashboard_header_overrides_copy() {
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
