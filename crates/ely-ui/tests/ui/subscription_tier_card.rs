//! 0466 SubscriptionTierCard: generated from compose; renders and answers its checks.

use ely_nsh_finance::{subscription_tier_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(subscription_tier_card().on_subscribe(move |e: &ely_nsh_finance::SubscriptionTierCardEvent| { let ely_nsh_finance::SubscriptionTierCardEvent::Subscribe(t, b) = e; said.set(format!("sub {t} {b}").into()) })))
}

#[test]
fn subscription_tier_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SELECT PLAN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sub 0 0").unwrap(), "missing {}; on screen: {:?}", "text:said:sub 0 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SU_BILLING".into(), "QV0S0".into()), ("SU_BILLINGS".into(), "QV1S0 | QV1S1".into()), ("SU_INCLUDES".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("SU_SUBSCRIBE".into(), "QV3S0".into()), ("SU_TIERS".into(), "QV4S0".into()), ("SU_TIER_NAMES".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("SU_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(subscription_tier_card().on_subscribe(move |e: &ely_nsh_finance::SubscriptionTierCardEvent| { let ely_nsh_finance::SubscriptionTierCardEvent::Subscribe(t, b) = e; said.set(format!("sub {t} {b}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(subscription_tier_card().on_subscribe(move |e: &ely_nsh_finance::SubscriptionTierCardEvent| { let ely_nsh_finance::SubscriptionTierCardEvent::Subscribe(t, b) = e; said.set(format!("sub {t} {b}").into()) })))
}

#[test]
fn subscription_tier_card_overrides_copy() {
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
