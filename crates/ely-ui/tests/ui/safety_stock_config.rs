//! 0752 SafetyStockConfig: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{safety_stock_config};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(safety_stock_config().level(95.0).lead(9.0).daily(10.0).spread(4.0)))
}

#[test]
fn safety_stock_config_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Safety stock 20 units").unwrap(), "missing {}; on screen: {:?}", "label:Safety stock 20 units", app.screen().texts());
    assert!(app.screen().matches("label:Reorder point 110 units").unwrap(), "missing {}; on screen: {:?}", "label:Reorder point 110 units", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SS_LEAD".into(), "QV0S0".into()), ("SS_LEVEL".into(), "QV1S0".into()), ("SS_PERCENT".into(), "QV2S0 {value}".into()), ("SS_POINT".into(), "QV3S0".into()), ("SS_SAFETY".into(), "QV4S0".into()), ("SS_SAVE".into(), "QV5S0".into()), ("SS_SPREAD".into(), "QV6S0".into()), ("SS_TITLE".into(), "QV7S0".into()), ("SS_UNIT".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(safety_stock_config().level(95.0).lead(9.0).daily(10.0).spread(4.0)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(safety_stock_config().level(95.0).lead(9.0).daily(10.0).spread(4.0)))
}

#[test]
fn safety_stock_config_overrides_copy() {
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
