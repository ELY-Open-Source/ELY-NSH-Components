//! 2465 CommunicationLog: generated from compose; renders and answers its checks.

use ely_nsh_gov::{communication_log};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(communication_log().rows(vec![vec!["09:02".into(), "Command".into(), "Unit 7".into(), "CH 2".into(), "Hold the bridge".into()], vec!["09:05".into(), "Unit 3".into(), "Command".into(), "CH 1".into(), "Road clear".into()]]).on_select(move |i: &u32| said.set(format!("message {i}").into())))))
}

#[test]
fn communication_log_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Hold the bridge$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Hold the bridge$/i", app.screen().texts());
    app.press("text:/^Road clear$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:message 1").unwrap(), "missing {}; on screen: {:?}", "text:said:message 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CM_CHANNELS".into(), "QV0S0".into()), ("CM_CLEAR".into(), "QV1S0".into()), ("CM_COLUMNS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4".into()), ("CM_FIND".into(), "QV3S0".into()), ("CM_FIND_HINT".into(), "QV4S0".into()), ("CM_LOG".into(), "QV5S0".into()), ("CM_NONE".into(), "QV6S0".into()), ("CM_SORT".into(), "QV7S0 {column}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(communication_log().rows(vec![vec!["09:02".into(), "Command".into(), "Unit 7".into(), "CH 2".into(), "Hold the bridge".into()], vec!["09:05".into(), "Unit 3".into(), "Command".into(), "CH 1".into(), "Road clear".into()]]).on_select(move |i: &u32| said.set(format!("message {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(communication_log().rows(vec![vec!["09:02".into(), "Command".into(), "Unit 7".into(), "CH 2".into(), "Hold the bridge".into()], vec!["09:05".into(), "Unit 3".into(), "Command".into(), "CH 1".into(), "Road clear".into()]]).on_select(move |i: &u32| said.set(format!("message {i}").into())))))
}

#[test]
fn communication_log_overrides_copy() {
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
