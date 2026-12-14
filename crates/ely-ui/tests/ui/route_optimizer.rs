//! 0763 RouteOptimizer: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{route_optimizer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(route_optimizer().stops(vec!["DEPOT".into(), "OSLO S".into()]).times(vec!["08:00".into(), "08:40".into()]).saved(vec!["-12 KM".into(), "-18 MIN".into()]).on_apply(move || said.set("apply".into()))))
}

#[test]
fn route_optimizer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:-18 MIN").unwrap(), "missing {}; on screen: {:?}", "text:-18 MIN", app.screen().texts());
    app.press("text:APPLY ROUTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:apply").unwrap(), "missing {}; on screen: {:?}", "text:said:apply", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RO_APPLY".into(), "QV0S0".into()), ("RO_DISTANCE".into(), "QV1S0".into()), ("RO_DOWN".into(), "QV2S0 {delta}".into()), ("RO_NOW".into(), "QV3S0".into()), ("RO_ORDER".into(), "QV4S0".into()), ("RO_TIME".into(), "QV5S0".into()), ("RO_UP".into(), "QV6S0 {delta}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(route_optimizer().stops(vec!["DEPOT".into(), "OSLO S".into()]).times(vec!["08:00".into(), "08:40".into()]).saved(vec!["-12 KM".into(), "-18 MIN".into()]).on_apply(move || said.set("apply".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(route_optimizer().stops(vec!["DEPOT".into(), "OSLO S".into()]).times(vec!["08:00".into(), "08:40".into()]).saved(vec!["-12 KM".into(), "-18 MIN".into()]).on_apply(move || said.set("apply".into()))))
}

#[test]
fn route_optimizer_overrides_copy() {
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
