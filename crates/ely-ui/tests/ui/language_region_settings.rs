//! 0473 LanguageRegionSettings: generated from compose; renders and answers its checks.

use ely_nsh_finance::{language_region_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(language_region_settings().languages(vec!["ENGLISH".into()]).regions(vec!["UNITED STATES".into()])))
}

#[test]
fn language_region_settings_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Language").unwrap(), "missing {}; on screen: {:?}", "label:Language", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LR2_CLEAR".into(), "QV0S0".into()), ("LR2_DATES".into(), "QV1S0".into()), ("LR2_DATE_SAMPLES".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("LR2_LANGUAGE".into(), "QV3S0".into()), ("LR2_NUMBERS".into(), "QV4S0".into()), ("LR2_NUMBER_SAMPLES".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("LR2_PICK".into(), "QV6S0".into()), ("LR2_PREVIEW".into(), "QV7S0".into()), ("LR2_REGION".into(), "QV8S0".into()), ("LR2_SAMPLE".into(), "QV9S0 {number} {date}".into()), ("LR2_TITLE".into(), "QV10S0".into()), ("LR2_ZONE".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(language_region_settings().languages(vec!["ENGLISH".into()]).regions(vec!["UNITED STATES".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(language_region_settings().languages(vec!["ENGLISH".into()]).regions(vec!["UNITED STATES".into()])))
}

#[test]
fn language_region_settings_overrides_copy() {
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
