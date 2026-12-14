//! 0747 ReplenishmentSuggest: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{replenishment_suggest};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(replenishment_suggest().skus(vec!["LP-1".into(), "RG-2".into()]).quantities(vec![2.0, 1.0]).costs(vec![50.0, 50.5]).currency("EUR").on_order(move |v: &Vec<f64>| said.set(format!("order {}", v.iter().sum::<f64>()).into()))))
}

#[test]
fn replenishment_suggest_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Estimated order cost 150.50 EUR").unwrap(), "missing {}; on screen: {:?}", "label:Estimated order cost 150.50 EUR", app.screen().texts());
    app.press("text:PLACE ORDERS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:order 3").unwrap(), "missing {}; on screen: {:?}", "text:said:order 3", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RS_ORDER".into(), "QV0S0".into()), ("RS_TITLE".into(), "QV1S0".into()), ("RS_TOTAL".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(replenishment_suggest().skus(vec!["LP-1".into(), "RG-2".into()]).quantities(vec![2.0, 1.0]).costs(vec![50.0, 50.5]).currency("EUR").on_order(move |v: &Vec<f64>| said.set(format!("order {}", v.iter().sum::<f64>()).into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(replenishment_suggest().skus(vec!["LP-1".into(), "RG-2".into()]).quantities(vec![2.0, 1.0]).costs(vec![50.0, 50.5]).currency("EUR").on_order(move |v: &Vec<f64>| said.set(format!("order {}", v.iter().sum::<f64>()).into()))))
}

#[test]
fn replenishment_suggest_overrides_copy() {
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
