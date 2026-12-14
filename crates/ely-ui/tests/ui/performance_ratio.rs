//! 2322 PerformanceRatio: generated from compose; renders and answers its checks.

use ely_nsh_energy::{performance_ratio};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(performance_ratio().ratio(81.4).yields(vec!["52.1 MWh".into(), "42.4 MWh".into()]))))
}

#[test]
fn performance_ratio_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:42.4 MWh").unwrap(), "missing {}; on screen: {:?}", "text:42.4 MWh", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PR_FORMAT".into(), "QV0S0 {value}".into()), ("PR_HISTORY".into(), "QV1S0".into()), ("PR_PERCENT".into(), "QV2S0".into()), ("PR_SERIES".into(), "QV3S0".into()), ("PR_TERMS".into(), "QV4S0 | QV4S1".into()), ("PR_TODAY".into(), "QV5S0".into()), ("PR_YIELD".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(performance_ratio().ratio(81.4).yields(vec!["52.1 MWh".into(), "42.4 MWh".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(performance_ratio().ratio(81.4).yields(vec!["52.1 MWh".into(), "42.4 MWh".into()]))))
}

#[test]
fn performance_ratio_overrides_copy() {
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
