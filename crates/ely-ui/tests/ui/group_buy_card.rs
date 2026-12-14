//! 0673 GroupBuyCard: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{group_buy_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(group_buy_card().names(vec!["ANA".into()]).needed(3).price("$19").solo("$29").on_join(move || said.set("join".into()))))
}

#[test]
fn group_buy_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$19").unwrap(), "missing {}; on screen: {:?}", "text:$19", app.screen().texts());
    app.press("text:JOIN GROUP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:join").unwrap(), "missing {}; on screen: {:?}", "text:said:join", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GB_CLOSED".into(), "QV0S0".into()), ("GB_CLOSES".into(), "QV1S0".into()), ("GB_FULL".into(), "QV2S0".into()), ("GB_INVITE".into(), "QV3S0".into()), ("GB_JOIN".into(), "QV4S0".into()), ("GB_JOINED".into(), "QV5S0".into()), ("GB_MORE".into(), "QV6S0 {n}".into()), ("GB_NEED".into(), "QV7S0 {n}".into()), ("GB_OVERFLOW".into(), "QV8S0 {n}".into()), ("GB_SOLO".into(), "QV9S0 {price}".into()), ("GB_TITLE".into(), "QV10S0".into()), ("GB_UNITS".into(), "QV11S0 | QV11S1 | QV11S2 | QV11S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(group_buy_card().names(vec!["ANA".into()]).needed(3).price("$19").solo("$29").on_join(move || said.set("join".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(group_buy_card().names(vec!["ANA".into()]).needed(3).price("$19").solo("$29").on_join(move || said.set("join".into()))))
}

#[test]
fn group_buy_card_overrides_copy() {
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
