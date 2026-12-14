//! 0805 ClaimTracker: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{claim_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(claim_tracker().claim("CLM-118").stage(1).values(vec!["640 EUR".into(), "-".into(), "-".into()]).messages(vec!["PHOTOS RECEIVED".into()]).senders(vec!["NORDPOST · DEC 3".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn claim_tracker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PHOTOS RECEIVED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CL_AMOUNTS".into(), "QV0S0".into()), ("CL_DONE".into(), "QV1S0".into()), ("CL_MESSAGES".into(), "QV2S0".into()), ("CL_NAMES".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("CL_NEXT".into(), "QV4S0".into()), ("CL_NONE".into(), "QV5S0".into()), ("CL_NOW".into(), "QV6S0".into()), ("CL_STAGES".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into()), ("CL_STEP".into(), "QV8S0 {n} {total} {name} {state}".into()), ("CL_TITLE".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(claim_tracker().claim("CLM-118").stage(1).values(vec!["640 EUR".into(), "-".into(), "-".into()]).messages(vec!["PHOTOS RECEIVED".into()]).senders(vec!["NORDPOST · DEC 3".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(claim_tracker().claim("CLM-118").stage(1).values(vec!["640 EUR".into(), "-".into(), "-".into()]).messages(vec!["PHOTOS RECEIVED".into()]).senders(vec!["NORDPOST · DEC 3".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn claim_tracker_overrides_copy() {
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
