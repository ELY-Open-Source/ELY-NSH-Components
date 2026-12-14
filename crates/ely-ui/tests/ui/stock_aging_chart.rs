//! 0751 StockAgingChart: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{stock_aging_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_aging_chart().warehouses(vec!["OSLO DC".into()]).bands(vec![vec![100.0], vec![40.0], vec![20.0], vec![12.0]])))
}

#[test]
fn stock_aging_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Over 90 days 12 units").unwrap(), "missing {}; on screen: {:?}", "label:Over 90 days 12 units", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AG_BANDS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("AG_CHART".into(), "QV1S0".into()), ("AG_OLD".into(), "QV2S0".into()), ("AG_UNIT".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_aging_chart().warehouses(vec!["OSLO DC".into()]).bands(vec![vec![100.0], vec![40.0], vec![20.0], vec![12.0]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_aging_chart().warehouses(vec!["OSLO DC".into()]).bands(vec![vec![100.0], vec![40.0], vec![20.0], vec![12.0]])))
}

#[test]
fn stock_aging_chart_overrides_copy() {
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
