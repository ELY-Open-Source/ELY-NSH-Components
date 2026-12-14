//! 2163 RefundEligibility: generated from compose; renders and answers its checks.

use ely_nsh_game::{refund_eligibility};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(refund_eligibility().item("Cape").days(3).played(0.5).on_request(move |i: &u32| said.set(format!("ask {i}").into())))))
}

#[test]
fn refund_eligibility_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ELIGIBLE FOR REFUND").unwrap(), "missing {}; on screen: {:?}", "text:ELIGIBLE FOR REFUND", app.screen().texts());
    app.press("text:REQUEST REFUND").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ask 0").unwrap(), "missing {}; on screen: {:?}", "text:said:ask 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RE_ASK".into(), "QV0S0".into()), ("RE_DAYS".into(), "QV1S0 {n}".into()), ("RE_HOURS".into(), "QV2S0 {n}".into()), ("RE_NO".into(), "QV3S0".into()), ("RE_NO_BODY".into(), "QV4S0".into()), ("RE_OK".into(), "QV5S0".into()), ("RE_OK_BODY".into(), "QV6S0".into()), ("RE_REASON".into(), "QV7S0".into()), ("RE_REASONS".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3".into()), ("RE_TERMS".into(), "QV9S0 | QV9S1 | QV9S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(refund_eligibility().item("Cape").days(3).played(0.5).on_request(move |i: &u32| said.set(format!("ask {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(refund_eligibility().item("Cape").days(3).played(0.5).on_request(move |i: &u32| said.set(format!("ask {i}").into())))))
}

#[test]
fn refund_eligibility_overrides_copy() {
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
