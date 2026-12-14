//! 0697 ReviewModeration: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{ReviewModerationEvent, review_moderation};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(review_moderation().authors(vec!["ANA".into()]).texts(vec!["GOOD".into()]).stars(vec![5]).on_decide(move |e: &ReviewModerationEvent| { let ReviewModerationEvent::Decide(i, p) = e; said.set(format!("decide {i} {p}").into()) })))
}

#[test]
fn review_moderation_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PUBLISH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:decide 0 true").unwrap(), "missing {}; on screen: {:?}", "text:said:decide 0 true", app.screen().texts());
    assert!(app.screen().matches("text:QUEUE CLEAR").unwrap(), "missing {}; on screen: {:?}", "text:QUEUE CLEAR", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RM_DECIDE".into(), "QV0S0".into()), ("RM_DONE".into(), "QV1S0".into()), ("RM_DONE_BODY".into(), "QV2S0".into()), ("RM_FLAGGED".into(), "QV3S0".into()), ("RM_KEYS".into(), "QV4S0 | QV4S1".into()), ("RM_STARS".into(), "QV5S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(review_moderation().authors(vec!["ANA".into()]).texts(vec!["GOOD".into()]).stars(vec![5]).on_decide(move |e: &ReviewModerationEvent| { let ReviewModerationEvent::Decide(i, p) = e; said.set(format!("decide {i} {p}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(review_moderation().authors(vec!["ANA".into()]).texts(vec!["GOOD".into()]).stars(vec![5]).on_decide(move |e: &ReviewModerationEvent| { let ReviewModerationEvent::Decide(i, p) = e; said.set(format!("decide {i} {p}").into()) })))
}

#[test]
fn review_moderation_overrides_copy() {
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
