//! 1106 DowngradeFlow: generated from compose; renders and answers its checks.

use ely_nsh_saas::{downgrade_flow};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(downgrade_flow().plans(vec!["Free".into()]).losses(vec!["SSO".into()]).ends("1 Jan"))))
}

#[test]
fn downgrade_flow_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:FREE").unwrap(), "missing {}; on screen: {:?}", "text:FREE", app.screen().texts());
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:SSO").unwrap(), "missing {}; on screen: {:?}", "text:SSO", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DF_AGREE".into(), "QV0S0".into()), ("DF_AGREE_HINT".into(), "QV1S0 {date}".into()), ("DF_BACK".into(), "QV2S0".into()), ("DF_FINISH".into(), "QV3S0".into()), ("DF_LOSE".into(), "QV4S0".into()), ("DF_LOSE_BODY".into(), "QV5S0 {date}".into()), ("DF_LOSSES".into(), "QV6S0".into()), ("DF_NEXT".into(), "QV7S0".into()), ("DF_PLAN".into(), "QV8S0".into()), ("DF_STEP".into(), "QV9S0 {n} {total} {name}".into()), ("DF_STEPS".into(), "QV10S0 | QV10S1 | QV10S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(downgrade_flow().plans(vec!["Free".into()]).losses(vec!["SSO".into()]).ends("1 Jan"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(downgrade_flow().plans(vec!["Free".into()]).losses(vec!["SSO".into()]).ends("1 Jan"))))
}

#[test]
fn downgrade_flow_overrides_copy() {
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
