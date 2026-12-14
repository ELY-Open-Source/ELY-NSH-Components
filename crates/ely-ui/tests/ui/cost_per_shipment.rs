//! 0799 CostPerShipment: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{cost_per_shipment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cost_per_shipment().months(vec!["OCT".into()]).parts(vec![vec![8.0], vec![2.0], vec![1.5], vec![0.5]]).average("12.00 EUR").change("-3.1%").currency("EUR")))
}

#[test]
fn cost_per_shipment_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:12.00 EUR").unwrap(), "missing {}; on screen: {:?}", "text:12.00 EUR", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CP_AVERAGE".into(), "QV0S0".into()), ("CP_CHART".into(), "QV1S0".into()), ("CP_DOWN".into(), "QV2S0 {delta}".into()), ("CP_PARTS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("CP_PERIOD".into(), "QV4S0".into()), ("CP_UP".into(), "QV5S0 {delta}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cost_per_shipment().months(vec!["OCT".into()]).parts(vec![vec![8.0], vec![2.0], vec![1.5], vec![0.5]]).average("12.00 EUR").change("-3.1%").currency("EUR")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cost_per_shipment().months(vec!["OCT".into()]).parts(vec![vec![8.0], vec![2.0], vec![1.5], vec![0.5]]).average("12.00 EUR").change("-3.1%").currency("EUR")))
}

#[test]
fn cost_per_shipment_overrides_copy() {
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
