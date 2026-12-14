//! 1042 ItemAnalysis: generated from compose; renders and answers its checks.

use ely_nsh_education::{item_analysis};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(item_analysis().rows(vec![vec!["Q7".into(), "0.91".into(), "0.05".into(), "Review".into()]]).on_select(move |i: &u32| said.set(format!("q {i}").into()))))
}

#[test]
fn item_analysis_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Q7").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:q 0").unwrap(), "missing {}; on screen: {:?}", "text:said:q 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IA_CHART".into(), "QV0S0".into()), ("IA_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("IA_EMPTY".into(), "QV2S0".into()), ("IA_LABEL".into(), "QV3S0".into()), ("IA_SERIES".into(), "QV4S0 | QV4S1".into()), ("IA_SORT".into(), "QV5S0 {column}".into()), ("IA_UNITS".into(), "QV6S0 | QV6S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(item_analysis().rows(vec![vec!["Q7".into(), "0.91".into(), "0.05".into(), "Review".into()]]).on_select(move |i: &u32| said.set(format!("q {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(item_analysis().rows(vec![vec!["Q7".into(), "0.91".into(), "0.05".into(), "Review".into()]]).on_select(move |i: &u32| said.set(format!("q {i}").into()))))
}

#[test]
fn item_analysis_overrides_copy() {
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
