//! 0812 BillingRulesEditor: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{billing_rules_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(billing_rules_editor().rules(vec!["PALLET IN".into()]).charges(vec!["4.50 / PALLET".into()]).fields(vec!["WEIGHT".into()])))
}

#[test]
fn billing_rules_editor_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:4.50 / PALLET").unwrap(), "missing {}; on screen: {:?}", "text:4.50 / PALLET", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BR_ADD".into(), "QV0S0".into()), ("BR_ADD_CONDITION".into(), "QV1S0".into()), ("BR_JOINS".into(), "QV2S0 | QV2S1".into()), ("BR_NEW".into(), "QV3S0".into()), ("BR_NONE".into(), "QV4S0".into()), ("BR_OPERATORS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("BR_PREVIEW".into(), "QV6S0".into()), ("BR_RATE".into(), "QV7S0".into()), ("BR_REMOVE".into(), "QV8S0 {n}".into()), ("BR_RULES".into(), "QV9S0".into()), ("BR_VALUE".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(billing_rules_editor().rules(vec!["PALLET IN".into()]).charges(vec!["4.50 / PALLET".into()]).fields(vec!["WEIGHT".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(billing_rules_editor().rules(vec!["PALLET IN".into()]).charges(vec!["4.50 / PALLET".into()]).fields(vec!["WEIGHT".into()])))
}

#[test]
fn billing_rules_editor_overrides_copy() {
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
