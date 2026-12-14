//! 0893 MedicationList: generated from compose; renders and answers its checks.

use ely_nsh_medical::{medication_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(medication_list().names(vec!["Metformin 500 mg".into(), "Amoxicillin 250 mg".into()]).doses(vec!["1 tab twice daily".into(), "".into()]).past(vec![1])))
}

#[test]
fn medication_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:METFORMIN 500 MG").unwrap(), "missing {}; on screen: {:?}", "text:METFORMIN 500 MG", app.screen().texts());
    assert!(!app.screen().matches("text:AMOXICILLIN 250 MG").unwrap(), "still shows {}; on screen: {:?}", "text:AMOXICILLIN 250 MG", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ML_LABEL".into(), "QV0S0".into()), ("ML_VIEW".into(), "QV1S0".into()), ("ML_VIEWS".into(), "QV2S0 | QV2S1".into()), ("ML_WORDS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 {title} | QV3S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(medication_list().names(vec!["Metformin 500 mg".into(), "Amoxicillin 250 mg".into()]).doses(vec!["1 tab twice daily".into(), "".into()]).past(vec![1])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(medication_list().names(vec!["Metformin 500 mg".into(), "Amoxicillin 250 mg".into()]).doses(vec!["1 tab twice daily".into(), "".into()]).past(vec![1])))
}

#[test]
fn medication_list_overrides_copy() {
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
