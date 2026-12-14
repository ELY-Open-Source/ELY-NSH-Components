//! 1098 ImpersonateBanner: generated from compose; renders and answers its checks.

use ely_nsh_saas::{impersonate_banner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(impersonate_banner().name("Ana Berg").until(0.0).on_exit(move || said.set("exit".into()))))
}

#[test]
fn impersonate_banner_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EXIT SESSION").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:exit").unwrap(), "missing {}; on screen: {:?}", "text:said:exit", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IB_EXIT".into(), "QV0S0".into()), ("IB_LEFT".into(), "QV1S0".into()), ("IB_MESSAGE".into(), "QV2S0 {name}".into()), ("IB_OVER".into(), "QV3S0".into()), ("IB_UNITS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(impersonate_banner().name("Ana Berg").until(0.0).on_exit(move || said.set("exit".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(impersonate_banner().name("Ana Berg").until(0.0).on_exit(move || said.set("exit".into()))))
}

#[test]
fn impersonate_banner_overrides_copy() {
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
