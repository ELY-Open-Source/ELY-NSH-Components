//! 2314 DemandResponseEvent: generated from compose; renders and answers its checks.

use ely_nsh_energy::{demand_response_event};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(demand_response_event().title("Peak shave").checked(true).on_join(move |b: &bool| said.set(format!("join {b}").into())))))
}

#[test]
fn demand_response_event_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Participate in event").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:join false").unwrap(), "missing {}; on screen: {:?}", "text:said:join false", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DR_IN".into(), "QV0S0".into()), ("DR_JOIN".into(), "QV1S0".into()), ("DR_KW".into(), "QV2S0".into()), ("DR_META".into(), "QV3S0".into()), ("DR_OUT".into(), "QV4S0".into()), ("DR_PERCENT".into(), "QV5S0 {value}".into()), ("DR_PROGRESS".into(), "QV6S0".into()), ("DR_SERIES".into(), "QV7S0".into()), ("DR_SITES".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(demand_response_event().title("Peak shave").checked(true).on_join(move |b: &bool| said.set(format!("join {b}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(demand_response_event().title("Peak shave").checked(true).on_join(move |b: &bool| said.set(format!("join {b}").into())))))
}

#[test]
fn demand_response_event_overrides_copy() {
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
