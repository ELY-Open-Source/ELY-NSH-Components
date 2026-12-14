//! 1881 ProfileHeader: generated from compose; renders and answers its checks.

use ely_nsh_social::{profile_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(profile_header().name("Mara Quinn").handle("@mara").on_message(move || said.set("message".into())))))
}

#[test]
fn profile_header_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Send message").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:message").unwrap(), "missing {}; on screen: {:?}", "text:said:message", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PH_COVER".into(), "QV0S0".into()), ("PH_FOLLOW".into(), "QV1S0".into()), ("PH_MESSAGE".into(), "QV2S0".into()), ("PH_NO_COVER".into(), "QV3S0".into()), ("PH_UNVERIFIED".into(), "QV4S0".into()), ("PH_VERIFIED".into(), "QV5S0".into()), ("PH_VERIFIED_SAY".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(profile_header().name("Mara Quinn").handle("@mara").on_message(move || said.set("message".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(profile_header().name("Mara Quinn").handle("@mara").on_message(move || said.set("message".into())))))
}

#[test]
fn profile_header_overrides_copy() {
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
