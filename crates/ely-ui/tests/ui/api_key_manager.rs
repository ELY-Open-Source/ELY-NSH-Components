//! 1097 ApiKeyManager: generated from compose; renders and answers its checks.

use ely_nsh_saas::{api_key_manager};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(api_key_manager().names(vec!["CI".into()]).prefixes(vec!["ely_live_8f".into()]).fresh("ely_live_8f2c91").on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn api_key_manager_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ely_live_8f2c91").unwrap(), "missing {}; on screen: {:?}", "text:ely_live_8f2c91", app.screen().texts());
    app.press("text:CI").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AK_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("AK_COPY".into(), "QV1S0".into()), ("AK_CREATE".into(), "QV2S0".into()), ("AK_EMPTY".into(), "QV3S0".into()), ("AK_LABEL".into(), "QV4S0".into()), ("AK_NAME".into(), "QV5S0".into()), ("AK_NAME_HINT".into(), "QV6S0".into()), ("AK_ONCE".into(), "QV7S0".into()), ("AK_ONCE_BODY".into(), "QV8S0".into()), ("AK_SCOPES".into(), "QV9S0".into()), ("AK_SCOPE_NAMES".into(), "QV10S0 | QV10S1 | QV10S2 | QV10S3".into()), ("AK_SORT".into(), "QV11S0 {column}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(api_key_manager().names(vec!["CI".into()]).prefixes(vec!["ely_live_8f".into()]).fresh("ely_live_8f2c91").on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(api_key_manager().names(vec!["CI".into()]).prefixes(vec!["ely_live_8f".into()]).fresh("ely_live_8f2c91").on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn api_key_manager_overrides_copy() {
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
