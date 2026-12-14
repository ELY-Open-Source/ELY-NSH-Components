//! 0824 AllergyList: generated from compose; renders and answers its checks.

use ely_nsh_medical::{allergy_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(allergy_list().allergens(vec!["Penicillin".into()]).reactions(vec!["Hives".into()]).severities(vec![2])))
}

#[test]
fn allergy_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PENICILLIN").unwrap(), "missing {}; on screen: {:?}", "text:PENICILLIN", app.screen().texts());
    assert!(app.screen().matches("text:Confirm all medications and contrast agents before administration.").unwrap(), "missing {}; on screen: {:?}", "text:Confirm all medications and contrast agents before administration.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AL_ADD".into(), "QV0S0".into()), ("AL_EMPTY".into(), "QV1S0".into()), ("AL_LABEL".into(), "QV2S0".into()), ("AL_LEVELS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("AL_SEVERE".into(), "QV4S0".into()), ("AL_SEVERE_BODY".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(allergy_list().allergens(vec!["Penicillin".into()]).reactions(vec!["Hives".into()]).severities(vec![2])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(allergy_list().allergens(vec!["Penicillin".into()]).reactions(vec!["Hives".into()]).severities(vec![2])))
}

#[test]
fn allergy_list_overrides_copy() {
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
