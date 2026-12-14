//! 1888 MutualFriends: generated from compose; renders and answers its checks.

use ely_nsh_social::{mutual_friends};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mutual_friends().names(vec!["Theo".into(), "Ines".into(), "Ola".into()]).on_open(move || said.set("open".into())))))
}

#[test]
fn mutual_friends_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SEE ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open").unwrap(), "missing {}; on screen: {:?}", "text:said:open", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MF_ALL".into(), "QV0S0".into()), ("MF_CLOSE".into(), "QV1S0".into()), ("MF_GRABBER".into(), "QV2S0".into()), ("MF_LABEL".into(), "QV3S0".into()), ("MF_MANY".into(), "QV4S0 {a} {b} {n}".into()), ("MF_MORE".into(), "QV5S0 {n}".into()), ("MF_NONE".into(), "QV6S0".into()), ("MF_ONE".into(), "QV7S0 {a}".into()), ("MF_OVERFLOW".into(), "QV8S0 {n}".into()), ("MF_TITLE".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mutual_friends().names(vec!["Theo".into(), "Ines".into(), "Ola".into()]).on_open(move || said.set("open".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mutual_friends().names(vec!["Theo".into(), "Ines".into(), "Ola".into()]).on_open(move || said.set("open".into())))))
}

#[test]
fn mutual_friends_overrides_copy() {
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
