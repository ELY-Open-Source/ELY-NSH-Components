//! 0534 SavedCardSelector: generated from compose; renders and answers its checks.

use ely_nsh_banking::{saved_card_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(saved_card_selector().cards(vec!["VISA 4821".into(), "AMEX 1007".into()]).expiries(vec!["09/29".into(), "01/28".into()])))
}

#[test]
fn saved_card_selector_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:VISA 4821").unwrap(), "missing {}; on screen: {:?}", "text:VISA 4821", app.screen().texts());
    assert!(app.screen().matches("text:SELECTED CARD").unwrap(), "missing {}; on screen: {:?}", "text:SELECTED CARD", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SC_CARD".into(), "QV0S0".into()), ("SC_CHECKED".into(), "QV1S0 {item}".into()), ("SC_EXPIRES".into(), "QV2S0 {date}".into()), ("SC_LABEL".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(saved_card_selector().cards(vec!["VISA 4821".into(), "AMEX 1007".into()]).expiries(vec!["09/29".into(), "01/28".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(saved_card_selector().cards(vec!["VISA 4821".into(), "AMEX 1007".into()]).expiries(vec!["09/29".into(), "01/28".into()])))
}

#[test]
fn saved_card_selector_overrides_copy() {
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
