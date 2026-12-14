//! 1192 SecretsManager: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{secrets_manager};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(secrets_manager().names(vec!["API_TOKEN".into(), "DB_URL".into()]).updated(vec!["1d".into(), "3d".into()]).on_delete(move |i: &u32| said.set(format!("del {i}").into())))))
}

#[test]
fn secrets_manager_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DB_URL").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:/^DELETE/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:DELETE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:del 1").unwrap(), "missing {}; on screen: {:?}", "text:said:del 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SM_ASK".into(), "QV0S0".into()), ("SM_DELETE".into(), "QV1S0 {name}".into()), ("SM_DONE".into(), "QV2S0".into()), ("SM_LABEL".into(), "QV3S0".into()), ("SM_NAME".into(), "QV4S0".into()), ("SM_NAME_HINT".into(), "QV5S0".into()), ("SM_NO".into(), "QV6S0".into()), ("SM_NONE".into(), "QV7S0".into()), ("SM_REVEAL".into(), "QV8S0".into()), ("SM_SAVE".into(), "QV9S0".into()), ("SM_UPDATED".into(), "QV10S0 {time}".into()), ("SM_VALUE".into(), "QV11S0".into()), ("SM_VALUE_HINT".into(), "QV12S0".into()), ("SM_YES".into(), "QV13S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(secrets_manager().names(vec!["API_TOKEN".into(), "DB_URL".into()]).updated(vec!["1d".into(), "3d".into()]).on_delete(move |i: &u32| said.set(format!("del {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(secrets_manager().names(vec!["API_TOKEN".into(), "DB_URL".into()]).updated(vec!["1d".into(), "3d".into()]).on_delete(move |i: &u32| said.set(format!("del {i}").into())))))
}

#[test]
fn secrets_manager_overrides_copy() {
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
