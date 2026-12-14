//! 0464 BeneficiaryForm: generated from compose; renders and answers its checks.

use ely_nsh_finance::{beneficiary_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(beneficiary_form().left(40.0)))
}

#[test]
fn beneficiary_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Full legal name").unwrap(), "missing {}; on screen: {:?}", "label:Full legal name", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BF_BORN".into(), "QV0S0".into()), ("BF_KEYS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("BF_LEFT".into(), "QV2S0 {n}".into()), ("BF_MONTHS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5 | QV3S6 | QV3S7 | QV3S8 | QV3S9 | QV3S10 | QV3S11".into()), ("BF_NAME".into(), "QV4S0".into()), ("BF_NAME_HINT".into(), "QV5S0".into()), ("BF_OVER".into(), "QV6S0".into()), ("BF_PICK".into(), "QV7S0".into()), ("BF_RELATION".into(), "QV8S0".into()), ("BF_RELATIONS".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3 | QV9S4 | QV9S5".into()), ("BF_SAVE".into(), "QV10S0".into()), ("BF_SHARE".into(), "QV11S0".into()), ("BF_TITLE".into(), "QV12S0".into()), ("BF_WEEKDAYS".into(), "QV13S0 | QV13S1 | QV13S2 | QV13S3 | QV13S4 | QV13S5 | QV13S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(beneficiary_form().left(40.0)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(beneficiary_form().left(40.0)))
}

#[test]
fn beneficiary_form_overrides_copy() {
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
