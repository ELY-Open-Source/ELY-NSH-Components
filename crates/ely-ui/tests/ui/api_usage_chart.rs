//! 1130 ApiUsageChart: generated from compose; renders and answers its checks.

use ely_nsh_saas::{api_usage_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(api_usage_chart().ticks(vec!["Mon".into(), "Tue".into()]).ok(vec![90.0, 80.0]).client(vec![5.0, 15.0]).server(vec![5.0, 5.0]).limit(1000.0)))
}

#[test]
fn api_usage_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:200").unwrap(), "missing {}; on screen: {:?}", "text:200", app.screen().texts());
    assert!(app.screen().matches("text:15.0%").unwrap(), "missing {}; on screen: {:?}", "text:15.0%", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AU_CHART".into(), "QV0S0".into()), ("AU_ITEMS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("AU_LIMIT".into(), "QV2S0".into()), ("AU_LIMIT_FORMAT".into(), "QV3S0 {value}".into()), ("AU_META".into(), "QV4S0".into()), ("AU_SERIES".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("AU_TITLE".into(), "QV6S0".into()), ("AU_TOTALS".into(), "QV7S0".into()), ("AU_UNIT".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(api_usage_chart().ticks(vec!["Mon".into(), "Tue".into()]).ok(vec![90.0, 80.0]).client(vec![5.0, 15.0]).server(vec![5.0, 5.0]).limit(1000.0)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(api_usage_chart().ticks(vec!["Mon".into(), "Tue".into()]).ok(vec![90.0, 80.0]).client(vec![5.0, 15.0]).server(vec![5.0, 5.0]).limit(1000.0)))
}

#[test]
fn api_usage_chart_overrides_copy() {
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
