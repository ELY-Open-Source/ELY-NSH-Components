//! 0599 ReviewSummary: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{review_summary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(review_summary().average(4.6).counts(vec![120, 40, 10, 3, 2]).on_filter(move |n: &u32| said.set(format!("stars {n}").into()))))
}

#[test]
fn review_summary_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:120").unwrap(), "missing {}; on screen: {:?}", "text:120", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RS_AVERAGE".into(), "QV0S0".into()), ("RS_OUT_OF".into(), "QV1S0".into()), ("RS_STAR".into(), "QV2S0 {n}".into()), ("RS_TITLE".into(), "QV3S0".into()), ("RS_TOTAL".into(), "QV4S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(review_summary().average(4.6).counts(vec![120, 40, 10, 3, 2]).on_filter(move |n: &u32| said.set(format!("stars {n}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(review_summary().average(4.6).counts(vec![120, 40, 10, 3, 2]).on_filter(move |n: &u32| said.set(format!("stars {n}").into()))))
}

#[test]
fn review_summary_overrides_copy() {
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
