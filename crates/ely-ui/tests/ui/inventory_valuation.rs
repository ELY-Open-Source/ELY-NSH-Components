//! 0758 InventoryValuation: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{inventory_valuation};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(inventory_valuation().categories(vec!["LIGHTING".into(), "RUGS".into()]).values(vec![vec![100.0, 110.0, 105.0], vec![50.0, 40.0, 60.0]]).currency("EUR")))
}

#[test]
fn inventory_valuation_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Total inventory value 150.00 EUR").unwrap(), "missing {}; on screen: {:?}", "label:Total inventory value 150.00 EUR", app.screen().texts());
    app.press("text:STANDARD COST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:Total inventory value 165.00 EUR").unwrap(), "missing {}; on screen: {:?}", "label:Total inventory value 165.00 EUR", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IV_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("IV_EMPTY".into(), "QV1S0".into()), ("IV_METHOD".into(), "QV2S0".into()), ("IV_METHODS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("IV_SHARE".into(), "QV4S0".into()), ("IV_TABLE".into(), "QV5S0".into()), ("IV_TOTAL".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(inventory_valuation().categories(vec!["LIGHTING".into(), "RUGS".into()]).values(vec![vec![100.0, 110.0, 105.0], vec![50.0, 40.0, 60.0]]).currency("EUR")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(inventory_valuation().categories(vec!["LIGHTING".into(), "RUGS".into()]).values(vec![vec![100.0, 110.0, 105.0], vec![50.0, 40.0, 60.0]]).currency("EUR")))
}

#[test]
fn inventory_valuation_overrides_copy() {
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
