//! 1131 DataImportWizard: generated from compose; renders and answers its checks.

use ely_nsh_saas::{data_import_wizard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(data_import_wizard().file("people.csv").columns(vec!["Email".into()]).fields(vec!["Email".into(), "Name".into()]).rows(10).skipped(vec!["Row 4: no email".into()]))))
}

#[test]
fn data_import_wizard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:people.csv").unwrap(), "missing {}; on screen: {:?}", "text:people.csv", app.screen().texts());
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:EMAIL").unwrap(), "missing {}; on screen: {:?}", "text:EMAIL", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DI_BACK".into(), "QV0S0".into()), ("DI_CHECKED".into(), "QV1S0 {item}".into()), ("DI_COUNTS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("DI_DROP_WORDS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 {n} | QV3S5".into()), ("DI_FILE".into(), "QV4S0".into()), ("DI_FINISH".into(), "QV5S0".into()), ("DI_NEXT".into(), "QV6S0".into()), ("DI_NONE".into(), "QV7S0".into()), ("DI_PICK".into(), "QV8S0".into()), ("DI_SKIPPED".into(), "QV9S0".into()), ("DI_STEP".into(), "QV10S0 {n} {total} {name}".into()), ("DI_STEPS".into(), "QV11S0 | QV11S1 | QV11S2".into()), ("DI_SUMMARY".into(), "QV12S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(data_import_wizard().file("people.csv").columns(vec!["Email".into()]).fields(vec!["Email".into(), "Name".into()]).rows(10).skipped(vec!["Row 4: no email".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(data_import_wizard().file("people.csv").columns(vec!["Email".into()]).fields(vec!["Email".into(), "Name".into()]).rows(10).skipped(vec!["Row 4: no email".into()]))))
}

#[test]
fn data_import_wizard_overrides_copy() {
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
