//! 0795 NeighborDelivery: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{neighbor_delivery};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(neighbor_delivery().recipient("ANA BERG")))
}

#[test]
fn neighbor_delivery_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NEIGHBOUR NAME").unwrap(), "missing {}; on screen: {:?}", "text:NEIGHBOUR NAME", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("NB_FOR".into(), "QV0S0 {name}".into()), ("NB_HAND".into(), "QV1S0".into()), ("NB_HOUSE".into(), "QV2S0".into()), ("NB_HOUSE_HINT".into(), "QV3S0".into()), ("NB_NAME".into(), "QV4S0".into()), ("NB_NAME_HINT".into(), "QV5S0".into()), ("NB_NOTIFY".into(), "QV6S0".into()), ("NB_OFF".into(), "QV7S0".into()), ("NB_ON".into(), "QV8S0".into()), ("NB_TITLE".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(neighbor_delivery().recipient("ANA BERG")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(neighbor_delivery().recipient("ANA BERG")))
}

#[test]
fn neighbor_delivery_overrides_copy() {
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
