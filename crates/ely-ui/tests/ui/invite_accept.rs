//! 1056 InviteAccept: generated from compose; renders and answers its checks.

use ely_nsh_saas::{invite_accept};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(invite_accept().workspace("Nord").inviter("Ana").role("Editor").members(vec!["Ana Berg".into()]).on_decline(move || said.set("decline".into()))))
}

#[test]
fn invite_accept_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DECLINE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:decline").unwrap(), "missing {}; on screen: {:?}", "text:said:decline", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IA_ACCEPT".into(), "QV0S0".into()), ("IA_BODY".into(), "QV1S0 {name} {role}".into()), ("IA_DECLINE".into(), "QV2S0".into()), ("IA_MEMBERS".into(), "QV3S0".into()), ("IA_MORE".into(), "QV4S0 {n}".into()), ("IA_OVERFLOW".into(), "QV5S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(invite_accept().workspace("Nord").inviter("Ana").role("Editor").members(vec!["Ana Berg".into()]).on_decline(move || said.set("decline".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(invite_accept().workspace("Nord").inviter("Ana").role("Editor").members(vec!["Ana Berg".into()]).on_decline(move || said.set("decline".into()))))
}

#[test]
fn invite_accept_overrides_copy() {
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
