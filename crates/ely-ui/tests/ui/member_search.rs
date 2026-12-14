//! 1917 MemberSearch: generated from compose; renders and answers its checks.

use ely_nsh_social::{member_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(member_search().names(vec!["Ola".into(), "Ines".into()]).roles(vec!["Member".into(), "Admin".into()]).on_select(move |i: &u32| said.set(format!("member {i}").into())))))
}

#[test]
fn member_search_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:INES").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:member 1").unwrap(), "missing {}; on screen: {:?}", "text:said:member 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MS_CLEAR".into(), "QV0S0".into()), ("MS_FIND".into(), "QV1S0".into()), ("MS_FOUND".into(), "QV2S0 {n}".into()), ("MS_LABEL".into(), "QV3S0".into()), ("MS_NONE".into(), "QV4S0".into()), ("MS_ROLES".into(), "QV5S0".into()), ("MS_SEARCH".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(member_search().names(vec!["Ola".into(), "Ines".into()]).roles(vec!["Member".into(), "Admin".into()]).on_select(move |i: &u32| said.set(format!("member {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(member_search().names(vec!["Ola".into(), "Ines".into()]).roles(vec!["Member".into(), "Admin".into()]).on_select(move |i: &u32| said.set(format!("member {i}").into())))))
}

#[test]
fn member_search_overrides_copy() {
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
