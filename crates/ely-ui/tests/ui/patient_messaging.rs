//! 0834 PatientMessaging: generated from compose; renders and answers its checks.

use ely_nsh_medical::{patient_messaging};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(patient_messaging().team("Dr. Lund").authors(vec!["Dr. Lund".into()]).messages(vec!["Your results look good.".into()]).times(vec!["09:12".into()]).me("Ingrid")))
}

#[test]
fn patient_messaging_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Your results look good.").unwrap(), "missing {}; on screen: {:?}", "text:Your results look good.", app.screen().texts());
    assert!(app.screen().matches("text:Typical clinic reply within one working day.").unwrap(), "missing {}; on screen: {:?}", "text:Typical clinic reply within one working day.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PM_KEYS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 {n} {max} | QV0S4".into()), ("PM_PLACEHOLDER".into(), "QV1S0".into()), ("PM_REPLY_TIME".into(), "QV2S0".into()), ("PM_STATUSES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("PM_THREAD".into(), "QV4S0".into()), ("PM_WORDS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 {n} | QV5S5".into()), ("PM_WRITE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(patient_messaging().team("Dr. Lund").authors(vec!["Dr. Lund".into()]).messages(vec!["Your results look good.".into()]).times(vec!["09:12".into()]).me("Ingrid")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(patient_messaging().team("Dr. Lund").authors(vec!["Dr. Lund".into()]).messages(vec!["Your results look good.".into()]).times(vec!["09:12".into()]).me("Ingrid")))
}

#[test]
fn patient_messaging_overrides_copy() {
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
