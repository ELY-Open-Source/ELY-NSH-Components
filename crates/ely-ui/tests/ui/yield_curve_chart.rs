//! 0434 YieldCurveChart: generated from compose; renders and answers its checks.

use ely_nsh_finance::{yield_curve_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(yield_curve_chart().maturities(vec!["3M".into(), "2Y".into(), "10Y".into()]).curves(vec![vec![5.3, 4.8, 4.3]])))
}

#[test]
fn yield_curve_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:-50").unwrap(), "missing {}; on screen: {:?}", "text:-50", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("YC_10Y".into(), "QV0S0".into()), ("YC_2Y".into(), "QV1S0".into()), ("YC_3M".into(), "QV2S0".into()), ("YC_INVERTED".into(), "QV3S0".into()), ("YC_NORMAL".into(), "QV4S0".into()), ("YC_SERIES".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("YC_SPREADS".into(), "QV6S0".into()), ("YC_SPREAD_NAMES".into(), "QV7S0 | QV7S1 | QV7S2".into()), ("YC_TITLE".into(), "QV8S0".into()), ("YC_UNIT".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(yield_curve_chart().maturities(vec!["3M".into(), "2Y".into(), "10Y".into()]).curves(vec![vec![5.3, 4.8, 4.3]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(yield_curve_chart().maturities(vec!["3M".into(), "2Y".into(), "10Y".into()]).curves(vec![vec![5.3, 4.8, 4.3]])))
}

#[test]
fn yield_curve_chart_overrides_copy() {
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
