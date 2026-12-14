//! 1900 GroupHeader: generated from compose; renders and answers its checks.

use ely_nsh_social::{group_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(group_header().name("Night Runners").total(240).on_invite(move || said.set("invite".into())))))
}

#[test]
fn group_header_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:INVITE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:invite").unwrap(), "missing {}; on screen: {:?}", "text:said:invite", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GH_COVER".into(), "QV0S0".into()), ("GH_HERE".into(), "QV1S0".into()), ("GH_INVITE".into(), "QV2S0".into()), ("GH_JOIN".into(), "QV3S0".into()), ("GH_JOINED".into(), "QV4S0".into()), ("GH_NO_COVER".into(), "QV5S0".into()), ("GH_PRIVATE".into(), "QV6S0".into()), ("GH_PUBLIC".into(), "QV7S0".into()), ("GH_TOTAL".into(), "QV8S0 {n}".into()), ("GH_WORDS".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3 | QV9S4 {n} | QV9S5 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(group_header().name("Night Runners").total(240).on_invite(move || said.set("invite".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(group_header().name("Night Runners").total(240).on_invite(move || said.set("invite".into())))))
}

#[test]
fn group_header_overrides_copy() {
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
