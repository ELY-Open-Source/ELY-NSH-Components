//! 0667 CouponCenter: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{coupon_center};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(coupon_center().values(vec!["$10 OFF".into(), "FREE SHIP".into()]).conditions(vec!["ON $50+".into(), "ANY".into()]).kinds(vec![1, 3]).on_claim(move |i: &u32| said.set(format!("claim {i}").into()))))
}

#[test]
fn coupon_center_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHIPPING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:$10 OFF").unwrap(), "still shows {}; on screen: {:?}", "text:$10 OFF", app.screen().texts());
    app.press("text:CLAIM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:claim 1").unwrap(), "missing {}; on screen: {:?}", "text:said:claim 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CQ_CLAIM".into(), "QV0S0".into()), ("CQ_CLAIMED".into(), "QV1S0".into()), ("CQ_KINDS".into(), "QV2S0".into()), ("CQ_KIND_NAMES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("CQ_TITLE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(coupon_center().values(vec!["$10 OFF".into(), "FREE SHIP".into()]).conditions(vec!["ON $50+".into(), "ANY".into()]).kinds(vec![1, 3]).on_claim(move |i: &u32| said.set(format!("claim {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(coupon_center().values(vec!["$10 OFF".into(), "FREE SHIP".into()]).conditions(vec!["ON $50+".into(), "ANY".into()]).kinds(vec![1, 3]).on_claim(move |i: &u32| said.set(format!("claim {i}").into()))))
}

#[test]
fn coupon_center_overrides_copy() {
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
