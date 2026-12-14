//! 0749 InventoryAdjustment: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{inventory_adjustment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(inventory_adjustment().sku("LP-1").stock(40.0)))
}

#[test]
fn inventory_adjustment_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:New balance 40 units").unwrap(), "missing {}; on screen: {:?}", "label:New balance 40 units", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IA_AFTER".into(), "QV0S0".into()), ("IA_CHANGE".into(), "QV1S0".into()), ("IA_CHANGE_HINT".into(), "QV2S0".into()), ("IA_NOTE".into(), "QV3S0".into()), ("IA_NOTE_HINT".into(), "QV4S0".into()), ("IA_NOW".into(), "QV5S0 {n}".into()), ("IA_POST".into(), "QV6S0".into()), ("IA_REASON".into(), "QV7S0".into()), ("IA_REASONS".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3 | QV8S4".into()), ("IA_UNIT".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(inventory_adjustment().sku("LP-1").stock(40.0)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(inventory_adjustment().sku("LP-1").stock(40.0)))
}

#[test]
fn inventory_adjustment_overrides_copy() {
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
