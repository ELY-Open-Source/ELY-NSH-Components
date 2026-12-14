//! 2434 KpiTicker: generated from compose; renders and answers its checks.

use ely_nsh_gov::{kpi_ticker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(kpi_ticker().lines(vec!["AQI 42 -3".into(), "BUS 96% +1".into()]).on_change(move |i: &u32| said.set(format!("line {i}").into())))))
}

#[test]
fn kpi_ticker_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:City KPI ticker: AQI 42 -3").unwrap(), "missing {}; on screen: {:?}", "label:City KPI ticker: AQI 42 -3", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("KT_LED_WORDS".into(), "QV0S0 {n} {total} | QV0S1 | QV0S2".into()), ("KT_PAGES".into(), "QV1S0".into()), ("KT_TICKER".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(kpi_ticker().lines(vec!["AQI 42 -3".into(), "BUS 96% +1".into()]).on_change(move |i: &u32| said.set(format!("line {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(kpi_ticker().lines(vec!["AQI 42 -3".into(), "BUS 96% +1".into()]).on_change(move |i: &u32| said.set(format!("line {i}").into())))))
}

#[test]
fn kpi_ticker_overrides_copy() {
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
