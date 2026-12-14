//! 2066 ContributorManager: generated from compose; renders and answers its checks.

use ely_nsh_media::{contributor_manager};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(contributor_manager().names(vec!["Ana".into()]).roles(vec![0]).stories(vec![4]).on_invite(move || said.set("invite".into())))))
}

#[test]
fn contributor_manager_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:INVITE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:invite").unwrap(), "missing {}; on screen: {:?}", "text:said:invite", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CO_ACTIVE".into(), "QV0S0".into()), ("CO_AWAY".into(), "QV1S0".into()), ("CO_INVITE".into(), "QV2S0".into()), ("CO_ROLE".into(), "QV3S0".into()), ("CO_ROLES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("CO_STORIES".into(), "QV5S0 {n}".into()), ("CO_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(contributor_manager().names(vec!["Ana".into()]).roles(vec![0]).stories(vec![4]).on_invite(move || said.set("invite".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(contributor_manager().names(vec!["Ana".into()]).roles(vec![0]).stories(vec![4]).on_invite(move || said.set("invite".into())))))
}

#[test]
fn contributor_manager_overrides_copy() {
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
