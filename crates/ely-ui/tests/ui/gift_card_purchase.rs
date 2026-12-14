//! 0676 GiftCardPurchase: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{GiftCardPurchaseEvent, gift_card_purchase};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(gift_card_purchase().amounts(vec![25.0, 50.0]).currency("USD").on_buy(move |e: &GiftCardPurchaseEvent| { let GiftCardPurchaseEvent::Buy(a, _) = e; said.set(format!("gift {a}").into()) })))
}

#[test]
fn gift_card_purchase_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ADD GIFT CARD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:gift 25").unwrap(), "missing {}; on screen: {:?}", "text:said:gift 25", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GP_AMOUNT".into(), "QV0S0".into()), ("GP_BUY".into(), "QV1S0".into()), ("GP_CARD".into(), "QV2S0".into()), ("GP_KEYS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("GP_MONTHS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5 | QV4S6 | QV4S7 | QV4S8 | QV4S9 | QV4S10 | QV4S11".into()), ("GP_NOTE".into(), "QV5S0".into()), ("GP_NOTE_HINT".into(), "QV6S0".into()), ("GP_OTHER".into(), "QV7S0".into()), ("GP_SEND".into(), "QV8S0".into()), ("GP_TITLE".into(), "QV9S0".into()), ("GP_TO".into(), "QV10S0".into()), ("GP_WEEKDAYS".into(), "QV11S0 | QV11S1 | QV11S2 | QV11S3 | QV11S4 | QV11S5 | QV11S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(gift_card_purchase().amounts(vec![25.0, 50.0]).currency("USD").on_buy(move |e: &GiftCardPurchaseEvent| { let GiftCardPurchaseEvent::Buy(a, _) = e; said.set(format!("gift {a}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(gift_card_purchase().amounts(vec![25.0, 50.0]).currency("USD").on_buy(move |e: &GiftCardPurchaseEvent| { let GiftCardPurchaseEvent::Buy(a, _) = e; said.set(format!("gift {a}").into()) })))
}

#[test]
fn gift_card_purchase_overrides_copy() {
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
