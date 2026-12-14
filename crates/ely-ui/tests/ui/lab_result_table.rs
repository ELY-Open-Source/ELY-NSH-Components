//! 0876 LabResultTable: generated from compose; renders and answers its checks.

use ely_nsh_medical::{lab_result_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lab_result_table().rows(vec![vec!["Sodium".into(), "139".into(), "mmol/L".into(), "135-145".into(), "".into()], vec!["Potassium".into(), "5.9".into(), "mmol/L".into(), "3.5-5.0".into(), "H".into()]])))
}

#[test]
fn lab_result_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Sodium").unwrap(), "missing {}; on screen: {:?}", "text:Sodium", app.screen().texts());
    app.press("label:Abnormal only").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:Sodium").unwrap(), "still shows {}; on screen: {:?}", "text:Sodium", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LT_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4".into()), ("LT_COUNTS".into(), "QV1S0".into()), ("LT_COUNT_NAMES".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("LT_EMPTY".into(), "QV3S0".into()), ("LT_LABEL".into(), "QV4S0".into()), ("LT_OFF".into(), "QV5S0".into()), ("LT_ON".into(), "QV6S0".into()), ("LT_ONLY".into(), "QV7S0".into()), ("LT_ONLY_HINT".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lab_result_table().rows(vec![vec!["Sodium".into(), "139".into(), "mmol/L".into(), "135-145".into(), "".into()], vec!["Potassium".into(), "5.9".into(), "mmol/L".into(), "3.5-5.0".into(), "H".into()]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lab_result_table().rows(vec![vec!["Sodium".into(), "139".into(), "mmol/L".into(), "135-145".into(), "".into()], vec!["Potassium".into(), "5.9".into(), "mmol/L".into(), "3.5-5.0".into(), "H".into()]])))
}

#[test]
fn lab_result_table_overrides_copy() {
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
