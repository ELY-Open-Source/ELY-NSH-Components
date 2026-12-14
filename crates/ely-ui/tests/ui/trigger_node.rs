//! 2610 TriggerNode: generated from compose; renders and answers its checks.

use ely_nsh_ai::{trigger_node};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trigger_node().kind(1).live(true).next("Mon 09:00").on_kind(move |i: &u32| said.set(format!("kind {i}").into())))))
}

#[test]
fn trigger_node_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Mon 09:00$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Mon 09:00$/i", app.screen().texts());
    app.press("text:WEBHOOK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:kind 2").unwrap(), "missing {}; on screen: {:?}", "text:said:kind 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TG_KIND".into(), "QV0S0".into()), ("TG_KINDS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("TG_LISTEN".into(), "QV2S0".into()), ("TG_LISTEN_HINT".into(), "QV3S0".into()), ("TG_NEXT".into(), "QV4S0".into()), ("TG_OFF".into(), "QV5S0".into()), ("TG_ON".into(), "QV6S0".into()), ("TG_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trigger_node().kind(1).live(true).next("Mon 09:00").on_kind(move |i: &u32| said.set(format!("kind {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trigger_node().kind(1).live(true).next("Mon 09:00").on_kind(move |i: &u32| said.set(format!("kind {i}").into())))))
}

#[test]
fn trigger_node_overrides_copy() {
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
