//! 0798 OnTimeRateChart: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{on_time_rate_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(on_time_rate_chart().weeks(vec!["W1".into(), "W2".into()]).carriers(vec!["NORDPOST".into()]).rates(vec![vec![94.0, 96.0]]).overall(95.0)))
}

#[test]
fn on_time_rate_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NORDPOST").unwrap(), "missing {}; on screen: {:?}", "text:NORDPOST", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("OT_CHART".into(), "QV0S0".into()), ("OT_HIDDEN".into(), "QV1S0".into()), ("OT_LEGEND".into(), "QV2S0".into()), ("OT_MARKS".into(), "QV3S0 | QV3S1".into()), ("OT_OVERALL".into(), "QV4S0".into()), ("OT_PERCENT".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(on_time_rate_chart().weeks(vec!["W1".into(), "W2".into()]).carriers(vec!["NORDPOST".into()]).rates(vec![vec![94.0, 96.0]]).overall(95.0)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(on_time_rate_chart().weeks(vec!["W1".into(), "W2".into()]).carriers(vec!["NORDPOST".into()]).rates(vec![vec![94.0, 96.0]]).overall(95.0)))
}

#[test]
fn on_time_rate_chart_overrides_copy() {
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
