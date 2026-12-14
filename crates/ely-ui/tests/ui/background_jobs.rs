//! 2563 BackgroundJobs: generated from compose; renders and answers its checks.

use ely_nsh_ai::{background_jobs};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(background_jobs().jobs(vec!["Index docs".into()]).progress(vec![0.4]).states(vec![1]).etas(vec![90.0]))))
}

#[test]
fn background_jobs_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Index docs/i").unwrap(), "missing {}; on screen: {:?}", "text:/Index docs/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BJ_RUNNING".into(), "QV0S0 {n}".into()), ("BJ_TITLE".into(), "QV1S0".into()), ("BJ_WORDS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5 {name} | QV2S6 {rate} | QV2S7 {eta} | QV2S8 {n} {total} | QV2S9 | QV2S10 | QV2S11 | QV2S12".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(background_jobs().jobs(vec!["Index docs".into()]).progress(vec![0.4]).states(vec![1]).etas(vec![90.0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(background_jobs().jobs(vec!["Index docs".into()]).progress(vec![0.4]).states(vec![1]).etas(vec![90.0]))))
}

#[test]
fn background_jobs_overrides_copy() {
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
