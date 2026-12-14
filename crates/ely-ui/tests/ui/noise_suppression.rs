//! 1936 NoiseSuppression: generated from compose; renders and answers its checks.

use ely_nsh_social::{noise_suppression};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(noise_suppression().checked(false).on_change(move |v: &bool| said.set(format!("filter {v}").into())))))
}

#[test]
fn noise_suppression_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Suppress noise").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:filter true").unwrap(), "missing {}; on screen: {:?}", "text:said:filter true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("NS_HINT".into(), "QV0S0".into()), ("NS_LABEL".into(), "QV1S0".into()), ("NS_LEVEL".into(), "QV2S0".into()), ("NS_LEVELS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("NS_NOTE".into(), "QV4S0".into()), ("NS_OFF".into(), "QV5S0".into()), ("NS_ON".into(), "QV6S0".into()), ("NS_READ".into(), "QV7S0 {value}".into()), ("NS_REMOVED".into(), "QV8S0".into()), ("NS_TITLE".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(noise_suppression().checked(false).on_change(move |v: &bool| said.set(format!("filter {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(noise_suppression().checked(false).on_change(move |v: &bool| said.set(format!("filter {v}").into())))))
}

#[test]
fn noise_suppression_overrides_copy() {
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
