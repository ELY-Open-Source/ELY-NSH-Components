//! 2480 ViolationReview: generated from compose; renders and answers its checks.

use ely_nsh_gov::{ViolationReviewEvent, violation_review};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(violation_review().case("V-55012").facts(vec!["B·82K19".into(), "Red light".into()]).on_decide(move |e: &ViolationReviewEvent| { let ViolationReviewEvent::Decide(a, _) = e; said.set(format!("approved {a}").into()) }))))
}

#[test]
fn violation_review_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^B·82K19$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^B·82K19$/i", app.screen().texts());
    app.press("text:APPROVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:approved true").unwrap(), "missing {}; on screen: {:?}", "text:said:approved true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VV_DECIDE".into(), "QV0S0".into()), ("VV_FACTS".into(), "QV1S0".into()), ("VV_GALLERY".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("VV_KEYS".into(), "QV3S0 | QV3S1".into()), ("VV_META".into(), "QV4S0".into()), ("VV_PHOTOS".into(), "QV5S0".into()), ("VV_REASON".into(), "QV6S0".into()), ("VV_REASONS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into()), ("VV_TERMS".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(violation_review().case("V-55012").facts(vec!["B·82K19".into(), "Red light".into()]).on_decide(move |e: &ViolationReviewEvent| { let ViolationReviewEvent::Decide(a, _) = e; said.set(format!("approved {a}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(violation_review().case("V-55012").facts(vec!["B·82K19".into(), "Red light".into()]).on_decide(move |e: &ViolationReviewEvent| { let ViolationReviewEvent::Decide(a, _) = e; said.set(format!("approved {a}").into()) }))))
}

#[test]
fn violation_review_overrides_copy() {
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
