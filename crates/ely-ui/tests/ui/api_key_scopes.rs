//! 2631 ApiKeyScopes: generated from compose; renders and answers its checks.

use ely_nsh_ai::{api_key_scopes};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(api_key_scopes().key("sk-…4f2a").scopes(vec!["read".into(), "write".into()]).granted(vec!["read".into()]).expires("2027-03-01"))))
}

#[test]
fn api_key_scopes_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:sk-…4f2a").unwrap(), "missing {}; on screen: {:?}", "text:sk-…4f2a", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AK_ASK".into(), "QV0S0".into()), ("AK_COPY".into(), "QV1S0".into()), ("AK_DONE".into(), "QV2S0".into()), ("AK_EXPIRES".into(), "QV3S0".into()), ("AK_KEYS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("AK_MONTHS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 | QV5S5 | QV5S6 | QV5S7 | QV5S8 | QV5S9 | QV5S10 | QV5S11".into()), ("AK_NO".into(), "QV6S0".into()), ("AK_REVOKE".into(), "QV7S0".into()), ("AK_SCOPES".into(), "QV8S0".into()), ("AK_WEEKDAYS".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3 | QV9S4 | QV9S5 | QV9S6".into()), ("AK_YES".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(api_key_scopes().key("sk-…4f2a").scopes(vec!["read".into(), "write".into()]).granted(vec!["read".into()]).expires("2027-03-01"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(api_key_scopes().key("sk-…4f2a").scopes(vec!["read".into(), "write".into()]).granted(vec!["read".into()]).expires("2027-03-01"))))
}

#[test]
fn api_key_scopes_overrides_copy() {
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
