//! 1223 RateLimitPanel: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{rate_limit_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(rate_limit_panel().limit(1000).used(820).reset(40).history(vec![10.0, 30.0]).ticks(vec!["1".into(), "2".into()]))))
}

#[test]
fn rate_limit_panel_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:180").unwrap(), "missing {}; on screen: {:?}", "text:180", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RT_LABEL".into(), "QV0S0".into()), ("RT_MARKS".into(), "QV1S0 | QV1S1".into()), ("RT_RATE".into(), "QV2S0".into()), ("RT_RESET".into(), "QV3S0 {n}".into()), ("RT_SERIES".into(), "QV4S0".into()), ("RT_TERMS".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("RT_TITLE".into(), "QV6S0".into()), ("RT_UNIT".into(), "QV7S0".into()), ("RT_USED".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(rate_limit_panel().limit(1000).used(820).reset(40).history(vec![10.0, 30.0]).ticks(vec!["1".into(), "2".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(rate_limit_panel().limit(1000).used(820).reset(40).history(vec![10.0, 30.0]).ticks(vec!["1".into(), "2".into()]))))
}

#[test]
fn rate_limit_panel_overrides_copy() {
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
