//! 2039 GiftSubscription: generated from compose; renders and answers its checks.

use ely_nsh_media::{GiftSubscriptionEvent, gift_subscription};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gift_subscription().creator("Sky").monthly(5.0).currency("$").on_gift(move |e: &GiftSubscriptionEvent| { let GiftSubscriptionEvent::Gift(_, m) = e; said.set(format!("gift {m}").into()) }))))
}

#[test]
fn gift_subscription_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:6 MONTHS").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SEND GIFT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:gift 6").unwrap(), "missing {}; on screen: {:?}", "text:said:gift 6", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GS_CLEAR".into(), "QV0S0".into()), ("GS_MONTHS".into(), "QV1S0".into()), ("GS_NOTE".into(), "QV2S0".into()), ("GS_NOTE_HINT".into(), "QV3S0".into()), ("GS_SEND".into(), "QV4S0".into()), ("GS_SPANS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("GS_TITLE".into(), "QV6S0 {name}".into()), ("GS_TO".into(), "QV7S0".into()), ("GS_TOTAL".into(), "QV8S0 {amount}".into()), ("GS_TO_HINT".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gift_subscription().creator("Sky").monthly(5.0).currency("$").on_gift(move |e: &GiftSubscriptionEvent| { let GiftSubscriptionEvent::Gift(_, m) = e; said.set(format!("gift {m}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gift_subscription().creator("Sky").monthly(5.0).currency("$").on_gift(move |e: &GiftSubscriptionEvent| { let GiftSubscriptionEvent::Gift(_, m) = e; said.set(format!("gift {m}").into()) }))))
}

#[test]
fn gift_subscription_overrides_copy() {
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
