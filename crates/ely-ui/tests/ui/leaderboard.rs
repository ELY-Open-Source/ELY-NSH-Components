//! 1030 Leaderboard: generated from compose; renders and answers its checks.

use ely_nsh_education::{leaderboard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(leaderboard().names(vec![vec!["Lina".into()], vec!["Omar".into()]]).points(vec![vec!["820".into()], vec!["3,100".into()]]).mine(vec!["#4 · 610".into(), "#9 · 2,050".into()])))
}

#[test]
fn leaderboard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LINA").unwrap(), "missing {}; on screen: {:?}", "text:LINA", app.screen().texts());
    app.press("text:MONTH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:OMAR").unwrap(), "missing {}; on screen: {:?}", "text:OMAR", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LB_EMPTY".into(), "QV0S0".into()), ("LB_LABEL".into(), "QV1S0".into()), ("LB_PERIOD".into(), "QV2S0".into()), ("LB_PERIODS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("LB_YOU".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(leaderboard().names(vec![vec!["Lina".into()], vec!["Omar".into()]]).points(vec![vec!["820".into()], vec!["3,100".into()]]).mine(vec!["#4 · 610".into(), "#9 · 2,050".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(leaderboard().names(vec![vec!["Lina".into()], vec!["Omar".into()]]).points(vec![vec!["820".into()], vec!["3,100".into()]]).mine(vec!["#4 · 610".into(), "#9 · 2,050".into()])))
}

#[test]
fn leaderboard_overrides_copy() {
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
