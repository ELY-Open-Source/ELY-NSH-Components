//! 1083 MembersTable: generated from compose; renders and answers its checks.

use ely_nsh_saas::{members_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(members_table().names(vec!["Ana Berg".into(), "Ben Lund".into()]).emails(vec!["ana@nord.io".into(), "ben@nord.io".into()]).roles(vec![0, 3]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn members_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:GUEST").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:Ben Lund").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MB_CLEAR".into(), "QV0S0".into()), ("MB_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("MB_EMPTY".into(), "QV2S0".into()), ("MB_FIND".into(), "QV3S0".into()), ("MB_INVITE".into(), "QV4S0".into()), ("MB_LABEL".into(), "QV5S0".into()), ("MB_ROLE".into(), "QV6S0".into()), ("MB_ROLES".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3 | QV7S4".into()), ("MB_SEARCH".into(), "QV8S0".into()), ("MB_SORT".into(), "QV9S0 {column}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(members_table().names(vec!["Ana Berg".into(), "Ben Lund".into()]).emails(vec!["ana@nord.io".into(), "ben@nord.io".into()]).roles(vec![0, 3]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(members_table().names(vec!["Ana Berg".into(), "Ben Lund".into()]).emails(vec!["ana@nord.io".into(), "ben@nord.io".into()]).roles(vec![0, 3]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn members_table_overrides_copy() {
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
