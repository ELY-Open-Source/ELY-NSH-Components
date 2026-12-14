//! 0519 CardControlsList: generated from compose; renders and answers its checks.

use ely_nsh_banking::{card_controls_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(card_controls_list().on(vec![0]).on_change(move |e: &ely_nsh_banking::CardControlsListEvent| { let ely_nsh_banking::CardControlsListEvent::Change(i, v) = e; said.set(format!("switch {i} {v}").into()) })))
}

#[test]
fn card_controls_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Online").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:switch 1 true").unwrap(), "missing {}; on screen: {:?}", "text:said:switch 1 true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CC_HINTS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4".into()), ("CC_NAMES".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4".into()), ("CC_NOTE".into(), "QV2S0".into()), ("CC_OFF".into(), "QV3S0".into()), ("CC_ON".into(), "QV4S0".into()), ("CC_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(card_controls_list().on(vec![0]).on_change(move |e: &ely_nsh_banking::CardControlsListEvent| { let ely_nsh_banking::CardControlsListEvent::Change(i, v) = e; said.set(format!("switch {i} {v}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(card_controls_list().on(vec![0]).on_change(move |e: &ely_nsh_banking::CardControlsListEvent| { let ely_nsh_banking::CardControlsListEvent::Change(i, v) = e; said.set(format!("switch {i} {v}").into()) })))
}

#[test]
fn card_controls_list_overrides_copy() {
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
