//! 0936 ProgressTracker: generated from compose; renders and answers its checks.

use ely_nsh_education::{progress_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(progress_tracker().modules(vec!["Tables".into(), "Charts".into()]).done(vec![4.0, 1.0]).totals(vec![4.0, 5.0])))
}

#[test]
fn progress_tracker_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Tables").unwrap(), "missing {}; on screen: {:?}", "text:Tables", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PT_CHART".into(), "QV0S0".into()), ("PT_COMPLETE".into(), "QV1S0".into()), ("PT_CURRENT".into(), "QV2S0".into()), ("PT_FORMAT".into(), "QV3S0 {value}".into()), ("PT_RING".into(), "QV4S0".into()), ("PT_SERIES".into(), "QV5S0 | QV5S1".into()), ("PT_STEP".into(), "QV6S0 {n} {total} {name} {state}".into()), ("PT_UNIT".into(), "QV7S0".into()), ("PT_UPCOMING".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(progress_tracker().modules(vec!["Tables".into(), "Charts".into()]).done(vec![4.0, 1.0]).totals(vec![4.0, 5.0])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(progress_tracker().modules(vec!["Tables".into(), "Charts".into()]).done(vec![4.0, 1.0]).totals(vec![4.0, 5.0])))
}

#[test]
fn progress_tracker_overrides_copy() {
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
