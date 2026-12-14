//! 2637 QualityMonitor: generated from compose; renders and answers its checks.

use ely_nsh_ai::{quality_monitor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(quality_monitor().figures(vec!["0.91".into(), "0.88".into(), "0.99".into()]).days(vec!["Mon".into(), "Tue".into()]).scores(vec![vec![0.92, 0.91], vec![0.9, 0.7]]).floor(0.8))))
}

#[test]
fn quality_monitor_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Quality floor Below floor/i").unwrap(), "missing {}; on screen: {:?}", "label:/Quality floor Below floor/i", app.screen().texts());
    assert!(app.screen().matches("text:0.88").unwrap(), "missing {}; on screen: {:?}", "text:0.88", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("QM_ABOVE".into(), "QV0S0".into()), ("QM_BELOW".into(), "QV1S0".into()), ("QM_CHART".into(), "QV2S0".into()), ("QM_FLOOR".into(), "QV3S0".into()), ("QM_METRICS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("QM_TODAY".into(), "QV5S0".into()), ("QM_UNIT".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(quality_monitor().figures(vec!["0.91".into(), "0.88".into(), "0.99".into()]).days(vec!["Mon".into(), "Tue".into()]).scores(vec![vec![0.92, 0.91], vec![0.9, 0.7]]).floor(0.8))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(quality_monitor().figures(vec!["0.91".into(), "0.88".into(), "0.99".into()]).days(vec!["Mon".into(), "Tue".into()]).scores(vec![vec![0.92, 0.91], vec![0.9, 0.7]]).floor(0.8))))
}

#[test]
fn quality_monitor_overrides_copy() {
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
