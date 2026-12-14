//! 1951 ContactSync: generated from compose; renders and answers its checks.

use ely_nsh_social::{contact_sync};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(contact_sync().checked(true).on_sync(move || said.set("sync".into())))))
}

#[test]
fn contact_sync_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SYNC NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sync").unwrap(), "missing {}; on screen: {:?}", "text:said:sync", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CS_ASK".into(), "QV0S0".into()), ("CS_CANCEL".into(), "QV1S0".into()), ("CS_DONE".into(), "QV2S0".into()), ("CS_FIGURES".into(), "QV3S0".into()), ("CS_HINT".into(), "QV4S0".into()), ("CS_ITEMS".into(), "QV5S0 | QV5S1".into()), ("CS_LABEL".into(), "QV6S0".into()), ("CS_LAST".into(), "QV7S0".into()), ("CS_OFF".into(), "QV8S0".into()), ("CS_ON".into(), "QV9S0".into()), ("CS_REMOVE".into(), "QV10S0".into()), ("CS_SYNC".into(), "QV11S0".into()), ("CS_UNITS".into(), "QV12S0 | QV12S1 {n} | QV12S2 {n} | QV12S3 {n} | QV12S4 {n}".into()), ("CS_YES".into(), "QV13S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(contact_sync().checked(true).on_sync(move || said.set("sync".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(contact_sync().checked(true).on_sync(move || said.set("sync".into())))))
}

#[test]
fn contact_sync_overrides_copy() {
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
