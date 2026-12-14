//! 0928 HealthTrendsDashboard: generated from compose; renders and answers its checks.

use ely_nsh_medical::{health_trends_dashboard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(health_trends_dashboard().metrics(vec!["RESTING HR".into()]).series(vec![vec![60.0, 58.0]]).on_period(move |i: &u32| said.set(format!("period {i}").into()))))
}

#[test]
fn health_trends_dashboard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MONTH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:period 1").unwrap(), "missing {}; on screen: {:?}", "text:said:period 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("HT_AXES".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4".into()), ("HT_GOALS".into(), "QV1S0".into()), ("HT_PERIOD".into(), "QV2S0".into()), ("HT_PERIODS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("HT_SERIES".into(), "QV4S0 | QV4S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(health_trends_dashboard().metrics(vec!["RESTING HR".into()]).series(vec![vec![60.0, 58.0]]).on_period(move |i: &u32| said.set(format!("period {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(health_trends_dashboard().metrics(vec!["RESTING HR".into()]).series(vec![vec![60.0, 58.0]]).on_period(move |i: &u32| said.set(format!("period {i}").into()))))
}

#[test]
fn health_trends_dashboard_overrides_copy() {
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
