//! 1073 SystemStatusCard: generated from compose; renders and answers its checks.

use ely_nsh_saas::{system_status_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(system_status_card().services(vec!["API".into()]).states(vec![1]).uptime(vec![99.9, 99.5]).on_open(move || said.set("open".into()))))
}

#[test]
fn system_status_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:API").unwrap(), "missing {}; on screen: {:?}", "text:API", app.screen().texts());
    app.press("text:Open status page").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open").unwrap(), "missing {}; on screen: {:?}", "text:said:open", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SS_ALL_UP".into(), "QV0S0".into()), ("SS_ISSUES".into(), "QV1S0".into()), ("SS_OPEN".into(), "QV2S0".into()), ("SS_STATES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("SS_TITLE".into(), "QV4S0".into()), ("SS_UPTIME".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(system_status_card().services(vec!["API".into()]).states(vec![1]).uptime(vec![99.9, 99.5]).on_open(move || said.set("open".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(system_status_card().services(vec!["API".into()]).states(vec![1]).uptime(vec![99.9, 99.5]).on_open(move || said.set("open".into()))))
}

#[test]
fn system_status_card_overrides_copy() {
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
