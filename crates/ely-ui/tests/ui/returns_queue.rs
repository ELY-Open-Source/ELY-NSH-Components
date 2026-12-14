//! 0701 ReturnsQueue: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{ReturnsQueueEvent, returns_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(returns_queue().rows(vec![vec!["RT-1".into(), "NS-1".into(), "LAMP".into(), "BROKEN".into()]]).notes(vec!["ARRIVED CRACKED".into()]).on_decide(move |e: &ReturnsQueueEvent| if let ReturnsQueueEvent::Decide(i, a) = e { said.set(format!("decide {i} {a}").into()) })))
}

#[test]
fn returns_queue_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RT-1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:ARRIVED CRACKED").unwrap(), "missing {}; on screen: {:?}", "text:ARRIVED CRACKED", app.screen().texts());
    app.press("text:APPROVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:decide 0 true").unwrap(), "missing {}; on screen: {:?}", "text:said:decide 0 true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RQ_APPROVE".into(), "QV0S0".into()), ("RQ_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("RQ_EMPTY".into(), "QV2S0".into()), ("RQ_HINT".into(), "QV3S0".into()), ("RQ_PHOTOS".into(), "QV4S0".into()), ("RQ_PHOTO_WORDS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("RQ_REJECT".into(), "QV6S0".into()), ("RQ_TABLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(returns_queue().rows(vec![vec!["RT-1".into(), "NS-1".into(), "LAMP".into(), "BROKEN".into()]]).notes(vec!["ARRIVED CRACKED".into()]).on_decide(move |e: &ReturnsQueueEvent| if let ReturnsQueueEvent::Decide(i, a) = e { said.set(format!("decide {i} {a}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(returns_queue().rows(vec![vec!["RT-1".into(), "NS-1".into(), "LAMP".into(), "BROKEN".into()]]).notes(vec!["ARRIVED CRACKED".into()]).on_decide(move |e: &ReturnsQueueEvent| if let ReturnsQueueEvent::Decide(i, a) = e { said.set(format!("decide {i} {a}").into()) })))
}

#[test]
fn returns_queue_overrides_copy() {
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
