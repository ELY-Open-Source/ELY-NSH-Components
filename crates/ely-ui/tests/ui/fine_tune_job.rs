//! 2596 FineTuneJob: generated from compose; renders and answers its checks.

use ely_nsh_ai::{fine_tune_job};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fine_tune_job().stage(2).progress(40.0).steps(vec!["100".into(), "200".into()]).train(vec![1.2, 0.9]).valid(vec![1.3, 1.0]).on_cancel(move || said.set("cancel".into())))))
}

#[test]
fn fine_tune_job_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CANCEL JOB").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:cancel").unwrap(), "missing {}; on screen: {:?}", "text:said:cancel", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FJ_CANCEL".into(), "QV0S0".into()), ("FJ_COMPLETE".into(), "QV1S0".into()), ("FJ_CURRENT".into(), "QV2S0".into()), ("FJ_LOSS".into(), "QV3S0".into()), ("FJ_PERCENT".into(), "QV4S0 {value}".into()), ("FJ_SERIES".into(), "QV5S0 | QV5S1".into()), ("FJ_STAGES".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into()), ("FJ_STEP".into(), "QV7S0 {n} {total} {name} {state}".into()), ("FJ_TRAINING".into(), "QV8S0".into()), ("FJ_UNIT".into(), "QV9S0".into()), ("FJ_UPCOMING".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fine_tune_job().stage(2).progress(40.0).steps(vec!["100".into(), "200".into()]).train(vec![1.2, 0.9]).valid(vec![1.3, 1.0]).on_cancel(move || said.set("cancel".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fine_tune_job().stage(2).progress(40.0).steps(vec!["100".into(), "200".into()]).train(vec![1.2, 0.9]).valid(vec![1.3, 1.0]).on_cancel(move || said.set("cancel".into())))))
}

#[test]
fn fine_tune_job_overrides_copy() {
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
