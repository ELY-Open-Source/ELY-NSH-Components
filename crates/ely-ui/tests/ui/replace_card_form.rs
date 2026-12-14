//! 0521 ReplaceCardForm: generated from compose; renders and answers its checks.

use ely_nsh_banking::{replace_card_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(replace_card_form().address(vec!["12 HARBOR ST".into()])))
}

#[test]
fn replace_card_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CURRENT CARD BLOCKED").unwrap(), "missing {}; on screen: {:?}", "text:CURRENT CARD BLOCKED", app.screen().texts());
    app.press("text:STOLEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:CURRENT CARD STAYS ACTIVE").unwrap(), "missing {}; on screen: {:?}", "text:CURRENT CARD STAYS ACTIVE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RX_ADDRESS".into(), "QV0S0".into()), ("RX_ADDRESS_LINES".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("RX_BLOCK".into(), "QV2S0".into()), ("RX_BLOCK_BODY".into(), "QV3S0".into()), ("RX_DELIVERY".into(), "QV4S0".into()), ("RX_FEES".into(), "QV5S0 | QV5S1".into()), ("RX_KEEP".into(), "QV6S0".into()), ("RX_KEEP_BODY".into(), "QV7S0".into()), ("RX_ORDER".into(), "QV8S0".into()), ("RX_REASON".into(), "QV9S0".into()), ("RX_REASONS".into(), "QV10S0 | QV10S1 | QV10S2 | QV10S3".into()), ("RX_SPEEDS".into(), "QV11S0 | QV11S1".into()), ("RX_TITLE".into(), "QV12S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(replace_card_form().address(vec!["12 HARBOR ST".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(replace_card_form().address(vec!["12 HARBOR ST".into()])))
}

#[test]
fn replace_card_form_overrides_copy() {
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
