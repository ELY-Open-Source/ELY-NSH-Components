//! 0753 DemandForecastChart: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{demand_forecast_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(demand_forecast_chart().ticks(vec!["W1".into(), "W2".into()]).actual(vec![40.0]).forecast(vec![38.0, 44.0]).values(vec!["8.2%".into(), "-1.4%".into(), "44".into()])))
}

#[test]
fn demand_forecast_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:8.2%").unwrap(), "missing {}; on screen: {:?}", "text:8.2%", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DF_CHART".into(), "QV0S0".into()), ("DF_HORIZON".into(), "QV1S0".into()), ("DF_HORIZONS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("DF_NAMES".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("DF_READINGS".into(), "QV4S0".into()), ("DF_SERIES".into(), "QV5S0 | QV5S1".into()), ("DF_UNIT".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(demand_forecast_chart().ticks(vec!["W1".into(), "W2".into()]).actual(vec![40.0]).forecast(vec![38.0, 44.0]).values(vec!["8.2%".into(), "-1.4%".into(), "44".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(demand_forecast_chart().ticks(vec!["W1".into(), "W2".into()]).actual(vec![40.0]).forecast(vec![38.0, 44.0]).values(vec!["8.2%".into(), "-1.4%".into(), "44".into()])))
}

#[test]
fn demand_forecast_chart_overrides_copy() {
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
