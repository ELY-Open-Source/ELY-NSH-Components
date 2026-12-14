//! 0849 ReferralCard: generated from compose; renders and answers its checks.

use ely_nsh_medical::{referral_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(referral_card().specialty("DERMATOLOGY").clinic("Bergen Skin Clinic").reason("Mole check").expires("2027-03-01").on_book(move || said.set("book".into()))))
}

#[test]
fn referral_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Bergen Skin Clinic").unwrap(), "missing {}; on screen: {:?}", "text:Bergen Skin Clinic", app.screen().texts());
    app.press("text:BOOK REFERRAL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:book").unwrap(), "missing {}; on screen: {:?}", "text:said:book", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RF_BOOK".into(), "QV0S0".into()), ("RF_DONE".into(), "QV1S0".into()), ("RF_NEXT".into(), "QV2S0".into()), ("RF_NOW".into(), "QV3S0".into()), ("RF_STAGES".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("RF_STEP".into(), "QV5S0 {n} {total} {name} {state}".into()), ("RF_VALID".into(), "QV6S0 {date}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(referral_card().specialty("DERMATOLOGY").clinic("Bergen Skin Clinic").reason("Mole check").expires("2027-03-01").on_book(move || said.set("book".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(referral_card().specialty("DERMATOLOGY").clinic("Bergen Skin Clinic").reason("Mole check").expires("2027-03-01").on_book(move || said.set("book".into()))))
}

#[test]
fn referral_card_overrides_copy() {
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
