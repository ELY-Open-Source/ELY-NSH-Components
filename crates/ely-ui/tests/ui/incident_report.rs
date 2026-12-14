//! 1025 IncidentReport: generated from compose; renders and answers its checks.

use ely_nsh_education::{incident_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(incident_report())))
}

#[test]
fn incident_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FILE REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Complete all required fields before filing.").unwrap(), "missing {}; on screen: {:?}", "text:Complete all required fields before filing.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IR_ACCOUNT".into(), "QV0S0".into()), ("IR_ACCOUNT_HINT".into(), "QV1S0".into()), ("IR_ADD".into(), "QV2S0".into()), ("IR_CLEAR".into(), "QV3S0".into()), ("IR_DATE_KEYS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("IR_FILE".into(), "QV5S0".into()), ("IR_KIND".into(), "QV6S0".into()), ("IR_KINDS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3 | QV7S4".into()), ("IR_MISSING".into(), "QV8S0".into()), ("IR_MONTHS".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3 | QV9S4 | QV9S5 | QV9S6 | QV9S7 | QV9S8 | QV9S9 | QV9S10 | QV9S11".into()), ("IR_PEOPLE".into(), "QV10S0".into()), ("IR_PEOPLE_HINT".into(), "QV11S0".into()), ("IR_PHOTOS".into(), "QV12S0".into()), ("IR_PHOTO_WORDS".into(), "QV13S0 | QV13S1 | QV13S2 | QV13S3 {name} | QV13S4 {name} {limit} | QV13S5 {n} | QV13S6 | QV13S7 | QV13S8 | QV13S9".into()), ("IR_PICK".into(), "QV14S0".into()), ("IR_REMOVE".into(), "QV15S0 {tag}".into()), ("IR_RESET".into(), "QV16S0".into()), ("IR_SEVERITIES".into(), "QV17S0 | QV17S1 | QV17S2".into()), ("IR_SEVERITY".into(), "QV18S0".into()), ("IR_TITLE".into(), "QV19S0".into()), ("IR_WEEKDAYS".into(), "QV20S0 | QV20S1 | QV20S2 | QV20S3 | QV20S4 | QV20S5 | QV20S6".into()), ("IR_WHEN".into(), "QV21S0".into()), ("IR_WHERE".into(), "QV22S0".into()), ("IR_WHERE_HINT".into(), "QV23S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(incident_report())))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(incident_report())))
}

#[test]
fn incident_report_overrides_copy() {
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
