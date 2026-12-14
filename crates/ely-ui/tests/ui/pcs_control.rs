//! 2342 PcsControl: generated from compose; renders and answers its checks.

use ely_nsh_energy::{PcsControlEvent, pcs_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pcs_control().active(-800.0).reactive(120.0).on_apply(move |e: &PcsControlEvent| if let PcsControlEvent::Apply(p, q) = e { said.set(format!("apply {p} {q}").into()) }))))
}

#[test]
fn pcs_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:APPLY SETPOINT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:apply -800 120").unwrap(), "missing {}; on screen: {:?}", "text:said:apply -800 120", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PS_ACTIVE".into(), "QV0S0".into()), ("PS_ACTIVE_HINT".into(), "QV1S0".into()), ("PS_APPLY".into(), "QV2S0".into()), ("PS_KVAR".into(), "QV3S0 {value}".into()), ("PS_KW".into(), "QV4S0".into()), ("PS_MODE".into(), "QV5S0".into()), ("PS_MODES".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("PS_MODE_WORDS".into(), "QV7S0 | QV7S1 {mode}".into()), ("PS_OFF".into(), "QV8S0".into()), ("PS_ON".into(), "QV9S0".into()), ("PS_REACTIVE".into(), "QV10S0".into()), ("PS_RUN".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pcs_control().active(-800.0).reactive(120.0).on_apply(move |e: &PcsControlEvent| if let PcsControlEvent::Apply(p, q) = e { said.set(format!("apply {p} {q}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pcs_control().active(-800.0).reactive(120.0).on_apply(move |e: &PcsControlEvent| if let PcsControlEvent::Apply(p, q) = e { said.set(format!("apply {p} {q}").into()) }))))
}

#[test]
fn pcs_control_overrides_copy() {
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
