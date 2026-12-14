//! 0670 MembershipTierCard: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{membership_tier_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(membership_tier_card().tiers(vec!["BRONZE".into(), "SILVER".into()]).value(1).progress(0.4).perks(vec!["FREE RETURNS".into()])))
}

#[test]
fn membership_tier_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:FREE RETURNS").unwrap(), "missing {}; on screen: {:?}", "text:FREE RETURNS", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MT_AHEAD".into(), "QV0S0".into()), ("MT_FORMAT".into(), "QV1S0 {value}".into()), ("MT_HERE".into(), "QV2S0".into()), ("MT_NEXT".into(), "QV3S0".into()), ("MT_NO_PERKS".into(), "QV4S0".into()), ("MT_PASSED".into(), "QV5S0".into()), ("MT_PERKS".into(), "QV6S0".into()), ("MT_STEP".into(), "QV7S0 {n} {total} {name} {state}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(membership_tier_card().tiers(vec!["BRONZE".into(), "SILVER".into()]).value(1).progress(0.4).perks(vec!["FREE RETURNS".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(membership_tier_card().tiers(vec!["BRONZE".into(), "SILVER".into()]).value(1).progress(0.4).perks(vec!["FREE RETURNS".into()])))
}

#[test]
fn membership_tier_card_overrides_copy() {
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
