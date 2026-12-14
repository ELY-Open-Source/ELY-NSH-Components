//! 1088 TeamDetail: generated from compose; renders and answers its checks.

use ely_nsh_saas::{team_detail};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(team_detail().name("Design").members(vec!["Ana".into()]).projects(vec!["Website".into()]).on_tab(move |i: &u32| said.set(format!("tab {i}").into())))))
}

#[test]
fn team_detail_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PROJECTS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tab 1").unwrap(), "missing {}; on screen: {:?}", "text:said:tab 1", app.screen().texts());
    assert!(app.screen().matches("text:WEBSITE").unwrap(), "missing {}; on screen: {:?}", "text:WEBSITE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TD_COUNT".into(), "QV0S0 {n}".into()), ("TD_LABEL".into(), "QV1S0".into()), ("TD_LEAVE".into(), "QV2S0".into()), ("TD_LEFT".into(), "QV3S0".into()), ("TD_NO".into(), "QV4S0".into()), ("TD_NO_PROJECTS".into(), "QV5S0".into()), ("TD_OFF".into(), "QV6S0".into()), ("TD_ON".into(), "QV7S0".into()), ("TD_PEOPLE".into(), "QV8S0".into()), ("TD_PRESENCE".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3 | QV9S4 {n} | QV9S5 {n}".into()), ("TD_PRIVATE".into(), "QV10S0".into()), ("TD_PRIVATE_HINT".into(), "QV11S0".into()), ("TD_PROJECTS".into(), "QV12S0".into()), ("TD_SURE".into(), "QV13S0".into()), ("TD_TABS".into(), "QV14S0 | QV14S1 | QV14S2".into()), ("TD_YES".into(), "QV15S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(team_detail().name("Design").members(vec!["Ana".into()]).projects(vec!["Website".into()]).on_tab(move |i: &u32| said.set(format!("tab {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(team_detail().name("Design").members(vec!["Ana".into()]).projects(vec!["Website".into()]).on_tab(move |i: &u32| said.set(format!("tab {i}").into())))))
}

#[test]
fn team_detail_overrides_copy() {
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
