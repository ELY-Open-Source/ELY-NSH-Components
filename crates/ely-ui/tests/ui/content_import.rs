//! 1006 ContentImport: generated from compose; renders and answers its checks.

use ely_nsh_education::{content_import};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(content_import().files(vec!["unit3.imscc".into()]).progress(vec![1.0]).states(vec![1]).on_import(move || said.set("import".into()))))
}

#[test]
fn content_import_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:START IMPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:import").unwrap(), "missing {}; on screen: {:?}", "text:said:import", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CI_ACCEPT".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("CI_DROP".into(), "QV1S0".into()), ("CI_DROP_WORDS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 {n} | QV2S5".into()), ("CI_IMPORT".into(), "QV3S0".into()), ("CI_JUMP".into(), "QV4S0 {field}".into()), ("CI_PROBLEMS".into(), "QV5S0 {n}".into()), ("CI_PROBLEMS_LABEL".into(), "QV6S0".into()), ("CI_SOURCE".into(), "QV7S0".into()), ("CI_SOURCES".into(), "QV8S0 | QV8S1 | QV8S2".into()), ("CI_SOURCE_HINTS".into(), "QV9S0 | QV9S1 | QV9S2".into()), ("CI_UPLOADS".into(), "QV10S0".into()), ("CI_UPLOAD_WORDS".into(), "QV11S0 | QV11S1 | QV11S2 | QV11S3 | QV11S4 | QV11S5 {name} | QV11S6 {rate} | QV11S7 {eta} | QV11S8 {n} {total} | QV11S9 | QV11S10 | QV11S11 | QV11S12".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(content_import().files(vec!["unit3.imscc".into()]).progress(vec![1.0]).states(vec![1]).on_import(move || said.set("import".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(content_import().files(vec!["unit3.imscc".into()]).progress(vec![1.0]).states(vec![1]).on_import(move || said.set("import".into()))))
}

#[test]
fn content_import_overrides_copy() {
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
