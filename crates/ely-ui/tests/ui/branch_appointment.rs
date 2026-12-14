//! 0587 BranchAppointment: generated from compose; renders and answers its checks.

use ely_nsh_banking::{branch_appointment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(branch_appointment().branches(vec!["HARBOR".into()]).hours(vec!["09:00".into(), "17:00".into()])))
}

#[test]
fn branch_appointment_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Select a branch").unwrap(), "missing {}; on screen: {:?}", "text:Select a branch", app.screen().texts());
    assert!(app.screen().matches("text:APPOINTMENT TOPIC").unwrap(), "missing {}; on screen: {:?}", "text:APPOINTMENT TOPIC", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BA_BOOK".into(), "QV0S0".into()), ("BA_BRANCH".into(), "QV1S0".into()), ("BA_BRANCH_PICK".into(), "QV2S0".into()), ("BA_DATE".into(), "QV3S0".into()), ("BA_KEYS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("BA_MISSING".into(), "QV5S0".into()), ("BA_MONTHS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6 | QV6S7 | QV6S8 | QV6S9 | QV6S10 | QV6S11".into()), ("BA_NOTE".into(), "QV7S0".into()), ("BA_NOTE_HINT".into(), "QV8S0".into()), ("BA_TIME".into(), "QV9S0".into()), ("BA_TITLE".into(), "QV10S0".into()), ("BA_TOPIC".into(), "QV11S0".into()), ("BA_TOPICS".into(), "QV12S0 | QV12S1 | QV12S2 | QV12S3".into()), ("BA_WEEKDAYS".into(), "QV13S0 | QV13S1 | QV13S2 | QV13S3 | QV13S4 | QV13S5 | QV13S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(branch_appointment().branches(vec!["HARBOR".into()]).hours(vec!["09:00".into(), "17:00".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(branch_appointment().branches(vec!["HARBOR".into()]).hours(vec!["09:00".into(), "17:00".into()])))
}

#[test]
fn branch_appointment_overrides_copy() {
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
