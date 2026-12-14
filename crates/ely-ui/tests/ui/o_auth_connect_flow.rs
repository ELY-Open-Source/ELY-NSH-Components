//! 1127 OAuthConnectFlow: generated from compose; renders and answers its checks.

use ely_nsh_saas::{o_auth_connect_flow};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(o_auth_connect_flow().app("Slack").scopes(vec!["Read channels".into(), "Post messages".into()]).stage(0).on_authorize(move |v: &Vec<String>| said.set(format!("grant {}", v.len()).into()))))
}

#[test]
fn o_auth_connect_flow_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Read channels").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:ALLOW ACCESS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:grant 1").unwrap(), "missing {}; on screen: {:?}", "text:said:grant 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("OA_ALLOW".into(), "QV0S0".into()), ("OA_ASKS".into(), "QV1S0 {app}".into()), ("OA_CANCEL".into(), "QV2S0".into()), ("OA_COMPLETE".into(), "QV3S0".into()), ("OA_CURRENT".into(), "QV4S0".into()), ("OA_DONE".into(), "QV5S0".into()), ("OA_DONE_BODY".into(), "QV6S0 {app}".into()), ("OA_FAILED".into(), "QV7S0".into()), ("OA_RETRY".into(), "QV8S0".into()), ("OA_STEP".into(), "QV9S0 {n} {total} {name} {state}".into()), ("OA_STEPS".into(), "QV10S0 | QV10S1 | QV10S2".into()), ("OA_UPCOMING".into(), "QV11S0".into()), ("OA_WAIT".into(), "QV12S0".into()), ("OA_WAIT_BODY".into(), "QV13S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(o_auth_connect_flow().app("Slack").scopes(vec!["Read channels".into(), "Post messages".into()]).stage(0).on_authorize(move |v: &Vec<String>| said.set(format!("grant {}", v.len()).into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(o_auth_connect_flow().app("Slack").scopes(vec!["Read channels".into(), "Post messages".into()]).stage(0).on_authorize(move |v: &Vec<String>| said.set(format!("grant {}", v.len()).into()))))
}

#[test]
fn o_auth_connect_flow_overrides_copy() {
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
