//! 1008 EnrollmentForm: generated from compose; renders and answers its checks.

use ely_nsh_education::{enrollment_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(enrollment_form().programmes(vec!["Day school".into()]))))
}

#[test]
fn enrollment_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:STUDENT NAME").unwrap(), "missing {}; on screen: {:?}", "text:STUDENT NAME", app.screen().texts());
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:GUARDIAN NAME").unwrap(), "missing {}; on screen: {:?}", "text:GUARDIAN NAME", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EF_BACK".into(), "QV0S0".into()), ("EF_BORN".into(), "QV1S0".into()), ("EF_CONSENT".into(), "QV2S0".into()), ("EF_CONSENT_HINT".into(), "QV3S0".into()), ("EF_DATE_KEYS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("EF_GUARDIAN".into(), "QV5S0".into()), ("EF_MONTHS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6 | QV6S7 | QV6S8 | QV6S9 | QV6S10 | QV6S11".into()), ("EF_NEXT".into(), "QV7S0".into()), ("EF_PHONE".into(), "QV8S0".into()), ("EF_PHONE_MASK".into(), "QV9S0".into()), ("EF_PROGRAMME".into(), "QV10S0".into()), ("EF_REVIEW".into(), "QV11S0".into()), ("EF_REVIEW_NAMES".into(), "QV12S0 | QV12S1 | QV12S2 | QV12S3 | QV12S4 | QV12S5".into()), ("EF_SEND".into(), "QV13S0".into()), ("EF_START".into(), "QV14S0".into()), ("EF_STEP".into(), "QV15S0 {n} {total} {name}".into()), ("EF_STEPS".into(), "QV16S0 | QV16S1 | QV16S2 | QV16S3".into()), ("EF_STUDENT".into(), "QV17S0".into()), ("EF_WEEKDAYS".into(), "QV18S0 | QV18S1 | QV18S2 | QV18S3 | QV18S4 | QV18S5 | QV18S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(enrollment_form().programmes(vec!["Day school".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(enrollment_form().programmes(vec!["Day school".into()]))))
}

#[test]
fn enrollment_form_overrides_copy() {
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
