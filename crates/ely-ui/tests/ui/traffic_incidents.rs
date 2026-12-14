//! 1641 TrafficIncidents: generated from compose; renders and answers its checks.

use ely_nsh_car::{traffic_incidents};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(traffic_incidents())))
}

#[test]
fn traffic_incidents_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NO INCIDENTS ON ROUTE.").unwrap(), "missing {}; on screen: {:?}", "text:NO INCIDENTS ON ROUTE.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TF_EMPTY".into(), "QV0S0".into()), ("TF_KINDS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("TF_LABEL".into(), "QV2S0".into()), ("TF_LINE".into(), "QV3S0 {kind} {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(traffic_incidents())))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(traffic_incidents())))
}

#[test]
fn traffic_incidents_overrides_copy() {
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
