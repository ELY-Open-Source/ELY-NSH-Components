//! 1942 SafetyNumber: generated from compose; renders and answers its checks.

use ely_nsh_social::{safety_number};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(safety_number().name("Theo").number("12345 67890 11111 22222").on_scan(move || said.set("scan".into())))))
}

#[test]
fn safety_number_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:67890").unwrap(), "missing {}; on screen: {:?}", "text:67890", app.screen().texts());
    app.press("text:SCAN CODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:scan").unwrap(), "missing {}; on screen: {:?}", "text:said:scan", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SN_NO".into(), "QV0S0".into()), ("SN_SAY".into(), "QV1S0".into()), ("SN_SCAN".into(), "QV2S0".into()), ("SN_SCAN_HINT".into(), "QV3S0".into()), ("SN_VERIFIED".into(), "QV4S0".into()), ("SN_VERIFIED_HINT".into(), "QV5S0".into()), ("SN_WITH".into(), "QV6S0 {name}".into()), ("SN_YES".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(safety_number().name("Theo").number("12345 67890 11111 22222").on_scan(move || said.set("scan".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(safety_number().name("Theo").number("12345 67890 11111 22222").on_scan(move || said.set("scan".into())))))
}

#[test]
fn safety_number_overrides_copy() {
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
