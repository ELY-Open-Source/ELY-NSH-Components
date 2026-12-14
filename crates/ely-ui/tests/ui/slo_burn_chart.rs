//! 1211 SloBurnChart: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{slo_burn_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(slo_burn_chart().days(vec!["1".into(), "2".into()]).remaining(vec![100.0, 80.0]).target(99.9).burn(2.0))))
}

#[test]
fn slo_burn_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:FAST BUDGET BURN").unwrap(), "missing {}; on screen: {:?}", "text:FAST BUDGET BURN", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SB_BURN".into(), "QV0S0".into()), ("SB_LABEL".into(), "QV1S0".into()), ("SB_LEFT".into(), "QV2S0".into()), ("SB_MARKS".into(), "QV3S0 | QV3S1".into()), ("SB_RATE".into(), "QV4S0 {n}".into()), ("SB_SERIES".into(), "QV5S0".into()), ("SB_TARGET".into(), "QV6S0 {n}".into()), ("SB_UNIT".into(), "QV7S0".into()), ("SB_VERDICTS".into(), "QV8S0 | QV8S1".into()), ("SB_VERDICT_BODIES".into(), "QV9S0 | QV9S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(slo_burn_chart().days(vec!["1".into(), "2".into()]).remaining(vec![100.0, 80.0]).target(99.9).burn(2.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(slo_burn_chart().days(vec!["1".into(), "2".into()]).remaining(vec![100.0, 80.0]).target(99.9).burn(2.0))))
}

#[test]
fn slo_burn_chart_overrides_copy() {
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
