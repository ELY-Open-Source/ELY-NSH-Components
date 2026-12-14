//! 1021 DormAssignment: generated from compose; renders and answers its checks.

use ely_nsh_education::{dorm_assignment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dorm_assignment().facts(vec!["North Hall".into(), "214".into()]).roommates(vec!["Ana".into()]).statuses(vec![3]).on_change(move || said.set("change".into()))))
}

#[test]
fn dorm_assignment_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:North Hall").unwrap(), "missing {}; on screen: {:?}", "text:North Hall", app.screen().texts());
    app.press("text:REQUEST SWAP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:change").unwrap(), "missing {}; on screen: {:?}", "text:said:change", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DM_CHANGE".into(), "QV0S0".into()), ("DM_NO_PHOTO".into(), "QV1S0".into()), ("DM_PHOTO".into(), "QV2S0".into()), ("DM_ROOMMATES".into(), "QV3S0".into()), ("DM_STATUSES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 {n} | QV4S5 {n}".into()), ("DM_STEPS".into(), "QV5S0".into()), ("DM_STEP_NAMES".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into()), ("DM_TERMS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into()), ("DM_TITLE".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dorm_assignment().facts(vec!["North Hall".into(), "214".into()]).roommates(vec!["Ana".into()]).statuses(vec![3]).on_change(move || said.set("change".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dorm_assignment().facts(vec!["North Hall".into(), "214".into()]).roommates(vec!["Ana".into()]).statuses(vec![3]).on_change(move || said.set("change".into()))))
}

#[test]
fn dorm_assignment_overrides_copy() {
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
