//! 0382 OrderTypeSelector: generated from compose; renders and answers its checks.

use ely_nsh_finance::{OrderTypeSelectorVariant, order_type_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(view().child(order_type_selector().on_change(move |i: &u32| said.set(format!("type {i}").into()))).child(order_type_selector().variant(OrderTypeSelectorVariant::Deposit))))
}

#[test]
fn order_type_selector_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Order type").unwrap(), "missing {}; on screen: {:?}", "label:Order type", app.screen().texts());
    assert!(app.screen().matches("label:Deposit method").unwrap(), "missing {}; on screen: {:?}", "label:Deposit method", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DM_FEES".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("DM_METHODS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("DM_TIMES".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("DM_TITLE".into(), "QV3S0".into()), ("OS_HINTS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("OS_TITLE".into(), "QV5S0".into()), ("OS_TYPES".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(view().child(order_type_selector().on_change(move |i: &u32| said.set(format!("type {i}").into()))).child(order_type_selector().variant(OrderTypeSelectorVariant::Deposit))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(view().child(order_type_selector().on_change(move |i: &u32| said.set(format!("type {i}").into()))).child(order_type_selector().variant(OrderTypeSelectorVariant::Deposit))))
}

#[test]
fn order_type_selector_overrides_copy() {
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
