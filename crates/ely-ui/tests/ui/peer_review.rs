//! 0965 PeerReview: generated from compose; renders and answers its checks.

use ely_nsh_education::{PeerReviewEvent, peer_review};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(peer_review().title("Lab report 3").criteria(vec!["Clarity".into()]).on_submit(move |e: &PeerReviewEvent| { let PeerReviewEvent::Submit(s, _) = e; said.set(format!("scores {s:?}").into()) })))
}

#[test]
fn peer_review_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:4 of 5").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT REVIEW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:scores [4]").unwrap(), "missing {}; on screen: {:?}", "text:said:scores [4]", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PR_BLIND".into(), "QV0S0".into()), ("PR_BY".into(), "QV1S0 {name}".into()), ("PR_COMMENT".into(), "QV2S0".into()), ("PR_FORMAT".into(), "QV3S0 {n} {total}".into()), ("PR_HINT".into(), "QV4S0".into()), ("PR_SEND".into(), "QV5S0".into()), ("PR_STEP".into(), "QV6S0 {n} {total}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(peer_review().title("Lab report 3").criteria(vec!["Clarity".into()]).on_submit(move |e: &PeerReviewEvent| { let PeerReviewEvent::Submit(s, _) = e; said.set(format!("scores {s:?}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(peer_review().title("Lab report 3").criteria(vec!["Clarity".into()]).on_submit(move |e: &PeerReviewEvent| { let PeerReviewEvent::Submit(s, _) = e; said.set(format!("scores {s:?}").into()) })))
}

#[test]
fn peer_review_overrides_copy() {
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
