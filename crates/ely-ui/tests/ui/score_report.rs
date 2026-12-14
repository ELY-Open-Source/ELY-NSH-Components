//! 0982 ScoreReport: generated from compose; renders and answers its checks.

use ely_nsh_education::{score_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(score_report().score(42.0).max(50.0).values(vec!["21/25".into(), "38 min".into(), "Top 10%".into()]).on_review(move || said.set("review".into()))))
}

#[test]
fn score_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:38 MIN").unwrap(), "missing {}; on screen: {:?}", "text:38 MIN", app.screen().texts());
    app.press("text:REVIEW ANSWERS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:review").unwrap(), "missing {}; on screen: {:?}", "text:said:review", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SC_FIGURES".into(), "QV0S0".into()), ("SC_ITEMS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("SC_MARKS".into(), "QV2S0 | QV2S1".into()), ("SC_REVIEW".into(), "QV3S0".into()), ("SC_SCORE".into(), "QV4S0".into()), ("SC_SERIES".into(), "QV5S0".into()), ("SC_TOPICS".into(), "QV6S0".into()), ("SC_UNIT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(score_report().score(42.0).max(50.0).values(vec!["21/25".into(), "38 min".into(), "Top 10%".into()]).on_review(move || said.set("review".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(score_report().score(42.0).max(50.0).values(vec!["21/25".into(), "38 min".into(), "Top 10%".into()]).on_review(move || said.set("review".into()))))
}

#[test]
fn score_report_overrides_copy() {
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
