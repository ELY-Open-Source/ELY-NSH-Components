//! 0712 ContainerTracker: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{container_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(container_tracker().number("MSCU1234567").vessel("NORD STAR").ports(vec!["ROTTERDAM".into(), "OSLO".into()]).times(vec!["APR 2".into(), "APR 9".into()]).leg(0).on_select(move |i: &u32| said.set(format!("port {i}").into()))))
}

#[test]
fn container_tracker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OSLO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:port 1").unwrap(), "missing {}; on screen: {:?}", "text:said:port 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CT_NOW".into(), "QV0S0".into()), ("CT_NUMBER".into(), "QV1S0".into()), ("CT_SEAL".into(), "QV2S0 {seal}".into()), ("CT_VOYAGE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(container_tracker().number("MSCU1234567").vessel("NORD STAR").ports(vec!["ROTTERDAM".into(), "OSLO".into()]).times(vec!["APR 2".into(), "APR 9".into()]).leg(0).on_select(move |i: &u32| said.set(format!("port {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(container_tracker().number("MSCU1234567").vessel("NORD STAR").ports(vec!["ROTTERDAM".into(), "OSLO".into()]).times(vec!["APR 2".into(), "APR 9".into()]).leg(0).on_select(move |i: &u32| said.set(format!("port {i}").into()))))
}

#[test]
fn container_tracker_overrides_copy() {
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
