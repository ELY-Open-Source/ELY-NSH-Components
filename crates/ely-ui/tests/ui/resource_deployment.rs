//! 2453 ResourceDeployment: generated from compose; renders and answers its checks.

use ely_nsh_gov::{ResourceDeploymentEvent, resource_deployment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(resource_deployment().resources(vec!["Pumps".into(), "Boats".into()]).free(vec![10.0, 1.0]).out(vec![2.0, 0.0]).sites(vec!["Dock 4".into()]).on_send(move |e: &ResourceDeploymentEvent| { let ResourceDeploymentEvent::Send(r, n, s) = e; said.set(format!("send {r} {n} {s}").into()) }))))
}

#[test]
fn resource_deployment_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = nsh_core::platform::Os::MacOs).unwrap();
    assert!(app.screen().matches("text:/^Dock 4$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Dock 4$/i", app.screen().texts());
    app.press_key("tab").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("tab").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("tab").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("pageup").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:DEPLOY UNITS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send 0 10 0").unwrap(), "missing {}; on screen: {:?}", "text:said:send 0 10 0", app.screen().texts());
    app.press("text:/^Boats$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:DEPLOY UNITS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send 1 1 0").unwrap(), "missing {}; on screen: {:?}", "text:said:send 1 1 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RD_COUNT".into(), "QV0S0".into()), ("RD_FREE".into(), "QV1S0 {n}".into()), ("RD_KIND".into(), "QV2S0".into()), ("RD_SEND".into(), "QV3S0".into()), ("RD_SERIES".into(), "QV4S0 | QV4S1".into()), ("RD_SITE".into(), "QV5S0".into()), ("RD_STOCK".into(), "QV6S0".into()), ("RD_UNIT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(resource_deployment().resources(vec!["Pumps".into(), "Boats".into()]).free(vec![10.0, 1.0]).out(vec![2.0, 0.0]).sites(vec!["Dock 4".into()]).on_send(move |e: &ResourceDeploymentEvent| { let ResourceDeploymentEvent::Send(r, n, s) = e; said.set(format!("send {r} {n} {s}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(resource_deployment().resources(vec!["Pumps".into(), "Boats".into()]).free(vec![10.0, 1.0]).out(vec![2.0, 0.0]).sites(vec!["Dock 4".into()]).on_send(move |e: &ResourceDeploymentEvent| { let ResourceDeploymentEvent::Send(r, n, s) = e; said.set(format!("send {r} {n} {s}").into()) }))))
}

#[test]
fn resource_deployment_overrides_copy() {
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
