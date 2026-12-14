//! 0514 CardFlipDetails: generated from compose; renders and answers its checks.

use ely_nsh_banking::{card_flip_details};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(card_flip_details().number("4000123412344821").expiry("09/29").code("123")))
}

#[test]
fn card_flip_details_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:HOLD TO REVEAL").unwrap(), "missing {}; on screen: {:?}", "text:HOLD TO REVEAL", app.screen().texts());
    assert!(!app.screen().matches("text:123").unwrap(), "still shows {}; on screen: {:?}", "text:123", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CF_BACK".into(), "QV0S0".into()), ("CF_COPY".into(), "QV1S0".into()), ("CF_FRONT".into(), "QV2S0".into()), ("CF_HIDE".into(), "QV3S0".into()), ("CF_HOLD".into(), "QV4S0".into()), ("CF_MASKED".into(), "QV5S0 {last4}".into()), ("CF_TERMS".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("CF_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(card_flip_details().number("4000123412344821").expiry("09/29").code("123")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(card_flip_details().number("4000123412344821").expiry("09/29").code("123")))
}

#[test]
fn card_flip_details_overrides_copy() {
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
