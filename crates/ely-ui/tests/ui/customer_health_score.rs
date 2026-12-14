//! 1153 CustomerHealthScore: generated from compose; renders and answers its checks.

use ely_nsh_saas::{customer_health_score};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(customer_health_score().account("Acme").score(35.0).factors(vec!["Logins".into()]).values(vec![0.3]).trend(vec![50.0, 35.0])))
}

#[test]
fn customer_health_score_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:At risk").unwrap(), "missing {}; on screen: {:?}", "text:At risk", app.screen().texts());
    assert!(app.screen().matches("text:30%").unwrap(), "missing {}; on screen: {:?}", "text:30%", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CH_BANDS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("CH_MARKS".into(), "QV1S0 | QV1S1".into()), ("CH_READOUT".into(), "QV2S0 {value}".into()), ("CH_SCORE".into(), "QV3S0".into()), ("CH_TREND".into(), "QV4S0".into()), ("CH_UNIT".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(customer_health_score().account("Acme").score(35.0).factors(vec!["Logins".into()]).values(vec![0.3]).trend(vec![50.0, 35.0])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(customer_health_score().account("Acme").score(35.0).factors(vec!["Logins".into()]).values(vec![0.3]).trend(vec![50.0, 35.0])))
}

#[test]
fn customer_health_score_overrides_copy() {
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
