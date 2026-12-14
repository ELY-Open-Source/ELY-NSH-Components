//! 1249 IamPolicyEditor: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{iam_policy_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(iam_policy_editor().actions(vec!["s3:GetObject".into(), "s3:PutObject".into()]).granted(vec!["s3:GetObject".into()]).resource("arn:aws:s3:::assets/*"))))
}

#[test]
fn iam_policy_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/\"Effect\": \"Allow\"/").unwrap(), "missing {}; on screen: {:?}", "text:/\"Effect\": \"Allow\"/", app.screen().texts());
    app.press("text:DENY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/\"Effect\": \"Deny\"/").unwrap(), "missing {}; on screen: {:?}", "text:/\"Effect\": \"Deny\"/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IP_ADD".into(), "QV0S0".into()), ("IP_ADD_ALL".into(), "QV1S0".into()), ("IP_ALL".into(), "QV2S0".into()), ("IP_COPY".into(), "QV3S0".into()), ("IP_COUNT".into(), "QV4S0 {n}".into()), ("IP_EFFECT".into(), "QV5S0".into()), ("IP_EFFECTS".into(), "QV6S0 | QV6S1".into()), ("IP_EMPTY".into(), "QV7S0".into()), ("IP_GRANTED".into(), "QV8S0".into()), ("IP_PREVIEW".into(), "QV9S0".into()), ("IP_REMOVE".into(), "QV10S0".into()), ("IP_REMOVE_ALL".into(), "QV11S0".into()), ("IP_RESOURCE".into(), "QV12S0".into()), ("IP_RESOURCE_HINT".into(), "QV13S0".into()), ("IP_SAVE".into(), "QV14S0".into()), ("IP_SEARCH".into(), "QV15S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(iam_policy_editor().actions(vec!["s3:GetObject".into(), "s3:PutObject".into()]).granted(vec!["s3:GetObject".into()]).resource("arn:aws:s3:::assets/*"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(iam_policy_editor().actions(vec!["s3:GetObject".into(), "s3:PutObject".into()]).granted(vec!["s3:GetObject".into()]).resource("arn:aws:s3:::assets/*"))))
}

#[test]
fn iam_policy_editor_overrides_copy() {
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
