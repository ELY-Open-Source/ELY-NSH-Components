//! 1096 SessionManager: generated from compose; renders and answers its checks.

use ely_nsh_saas::{session_manager};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(session_manager().devices(vec!["MacBook".into(), "iPhone".into()]).places(vec!["Oslo".into(), "Bergen".into()]).times(vec!["now".into(), "2d".into()]).on_revoke(move |i: &u32| said.set(format!("revoke {i}").into())))))
}

#[test]
fn session_manager_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:IPHONE").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:REVOKE IPHONE").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:REVOKE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:revoke 1").unwrap(), "missing {}; on screen: {:?}", "text:said:revoke 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SM_DONE".into(), "QV0S0".into()), ("SM_EMPTY".into(), "QV1S0".into()), ("SM_LABEL".into(), "QV2S0".into()), ("SM_NO".into(), "QV3S0".into()), ("SM_OTHERS".into(), "QV4S0".into()), ("SM_REVOKE".into(), "QV5S0 {device}".into()), ("SM_SEEN".into(), "QV6S0 {place} {time}".into()), ("SM_SURE".into(), "QV7S0".into()), ("SM_THIS".into(), "QV8S0 {place}".into()), ("SM_YES".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(session_manager().devices(vec!["MacBook".into(), "iPhone".into()]).places(vec!["Oslo".into(), "Bergen".into()]).times(vec!["now".into(), "2d".into()]).on_revoke(move |i: &u32| said.set(format!("revoke {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(session_manager().devices(vec!["MacBook".into(), "iPhone".into()]).places(vec!["Oslo".into(), "Bergen".into()]).times(vec!["now".into(), "2d".into()]).on_revoke(move |i: &u32| said.set(format!("revoke {i}").into())))))
}

#[test]
fn session_manager_overrides_copy() {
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
