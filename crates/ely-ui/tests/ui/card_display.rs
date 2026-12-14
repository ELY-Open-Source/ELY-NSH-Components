//! 0513 CardDisplay: generated from compose; renders and answers its checks.

use ely_nsh_banking::{card_display};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(card_display().bank("NORD").network("VISA").last4("4821").holder("A LEE").expiry("09/29")))
}

#[test]
fn card_display_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:VISA").unwrap(), "missing {}; on screen: {:?}", "text:VISA", app.screen().texts());
    assert!(app.screen().matches("text:09/29").unwrap(), "missing {}; on screen: {:?}", "text:09/29", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CD_LABEL".into(), "QV0S0 {bank} {last4}".into()), ("CD_MASKED".into(), "QV1S0 {last4}".into()), ("CD_NUMBER".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(card_display().bank("NORD").network("VISA").last4("4821").holder("A LEE").expiry("09/29")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(card_display().bank("NORD").network("VISA").last4("4821").holder("A LEE").expiry("09/29")))
}

#[test]
fn card_display_overrides_copy() {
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
