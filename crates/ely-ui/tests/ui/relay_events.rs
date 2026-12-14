//! 2312 RelayEvents: generated from compose; renders and answers its checks.

use ely_nsh_energy::{relay_events};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(relay_events().lines(vec!["INFO: Feeder 12 overcurrent pickup".into()]))))
}

#[test]
fn relay_events_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Feeder 12 overcurrent/").unwrap(), "missing {}; on screen: {:?}", "text:/Feeder 12 overcurrent/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RE_FILTER".into(), "QV0S0".into()), ("RE_FOLLOW".into(), "QV1S0".into()), ("RE_LEVELS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("RE_LOG".into(), "QV3S0".into()), ("RE_PAUSED".into(), "QV4S0".into()), ("RE_TITLE".into(), "QV5S0".into()), ("RE_TRIPS".into(), "QV6S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(relay_events().lines(vec!["INFO: Feeder 12 overcurrent pickup".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(relay_events().lines(vec!["INFO: Feeder 12 overcurrent pickup".into()]))))
}

#[test]
fn relay_events_overrides_copy() {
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
