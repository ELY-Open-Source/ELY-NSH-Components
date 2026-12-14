//! 1089 UserProfileDrawer: generated from compose; renders and answers its checks.

use ely_nsh_saas::{user_profile_drawer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(user_profile_drawer().open(true).name("Ana Berg").facts(vec!["ana@nord.io".into()]).on_deactivate(move || said.set("deactivate".into()))))
}

#[test]
fn user_profile_drawer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ana@nord.io").unwrap(), "missing {}; on screen: {:?}", "text:ana@nord.io", app.screen().texts());
    app.press("text:DEACTIVATE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:deactivate").unwrap(), "missing {}; on screen: {:?}", "text:said:deactivate", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("UP_CHANGE".into(), "QV0S0".into()), ("UP_CHECKED".into(), "QV1S0 {item}".into()), ("UP_CLOSE".into(), "QV2S0".into()), ("UP_DEACTIVATE".into(), "QV3S0".into()), ("UP_DETAILS".into(), "QV4S0".into()), ("UP_GRAB".into(), "QV5S0".into()), ("UP_PRESENCE".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into()), ("UP_ROLE".into(), "QV7S0".into()), ("UP_ROLES".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3".into()), ("UP_TERMS".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3".into()), ("UP_TITLE".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(user_profile_drawer().open(true).name("Ana Berg").facts(vec!["ana@nord.io".into()]).on_deactivate(move || said.set("deactivate".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(user_profile_drawer().open(true).name("Ana Berg").facts(vec!["ana@nord.io".into()]).on_deactivate(move || said.set("deactivate".into()))))
}

#[test]
fn user_profile_drawer_overrides_copy() {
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
