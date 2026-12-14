//! 0746 ReorderPointCard: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{reorder_point_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(reorder_point_card().sku("LP-1").stock(8.0).point(10.0).most(60.0).on_reorder(move || said.set("reorder".into()))))
}

#[test]
fn reorder_point_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CREATE PO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:reorder").unwrap(), "missing {}; on screen: {:?}", "text:said:reorder", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RP_DOWN".into(), "QV0S0 {delta}".into()), ("RP_GAUGE".into(), "QV1S0".into()), ("RP_MARKS".into(), "QV2S0 | QV2S1".into()), ("RP_ON_HAND".into(), "QV3S0".into()), ("RP_PLAN".into(), "QV4S0".into()), ("RP_POINT".into(), "QV5S0 {n}".into()), ("RP_REORDER".into(), "QV6S0".into()), ("RP_TERMS".into(), "QV7S0 | QV7S1 | QV7S2".into()), ("RP_UNIT".into(), "QV8S0".into()), ("RP_UP".into(), "QV9S0 {delta}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(reorder_point_card().sku("LP-1").stock(8.0).point(10.0).most(60.0).on_reorder(move || said.set("reorder".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(reorder_point_card().sku("LP-1").stock(8.0).point(10.0).most(60.0).on_reorder(move || said.set("reorder".into()))))
}

#[test]
fn reorder_point_card_overrides_copy() {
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
