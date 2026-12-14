//! 1100 GroupMapping: generated from compose; renders and answers its checks.

use ely_nsh_saas::{group_mapping};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(group_mapping().groups(vec!["eng-all".into()]).roles(vec!["Admin".into(), "Member".into()]).mapped(vec![1]).on_add(move |e: &ely_nsh_saas::GroupMappingEvent| { if let ely_nsh_saas::GroupMappingEvent::Add(_, r) = e { said.set(format!("add {r}").into()) } }))))
}

#[test]
fn group_mapping_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:eng-all").unwrap(), "missing {}; on screen: {:?}", "text:eng-all", app.screen().texts());
    app.press("text:ADD MAPPING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add 0").unwrap(), "missing {}; on screen: {:?}", "text:said:add 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GM_ADD".into(), "QV0S0".into()), ("GM_GROUP".into(), "QV1S0".into()), ("GM_GROUP_HINT".into(), "QV2S0".into()), ("GM_NOTE".into(), "QV3S0".into()), ("GM_PICK".into(), "QV4S0".into()), ("GM_ROLE".into(), "QV5S0".into()), ("GM_ROLE_FOR".into(), "QV6S0 {group}".into()), ("GM_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(group_mapping().groups(vec!["eng-all".into()]).roles(vec!["Admin".into(), "Member".into()]).mapped(vec![1]).on_add(move |e: &ely_nsh_saas::GroupMappingEvent| { if let ely_nsh_saas::GroupMappingEvent::Add(_, r) = e { said.set(format!("add {r}").into()) } }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(group_mapping().groups(vec!["eng-all".into()]).roles(vec!["Admin".into(), "Member".into()]).mapped(vec![1]).on_add(move |e: &ely_nsh_saas::GroupMappingEvent| { if let ely_nsh_saas::GroupMappingEvent::Add(_, r) = e { said.set(format!("add {r}").into()) } }))))
}

#[test]
fn group_mapping_overrides_copy() {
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
