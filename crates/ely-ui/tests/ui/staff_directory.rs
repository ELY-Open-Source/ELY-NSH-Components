//! 1018 StaffDirectory: generated from compose; renders and answers its checks.

use ely_nsh_education::{staff_directory};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(staff_directory().names(vec!["Ms Lund".into(), "Mr Berg".into()]).roles(vec!["Maths · B12".into(), "Science · Lab 2".into()]).departments(vec!["Maths".into(), "Science".into()])))
}

#[test]
fn staff_directory_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SCIENCE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:Maths · B12").unwrap(), "still shows {}; on screen: {:?}", "text:Maths · B12", app.screen().texts());
    assert!(app.screen().matches("text:Science · Lab 2").unwrap(), "missing {}; on screen: {:?}", "text:Science · Lab 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SD_ALL".into(), "QV0S0".into()), ("SD_CLEAR".into(), "QV1S0".into()), ("SD_DEPARTMENT".into(), "QV2S0".into()), ("SD_EMPTY".into(), "QV3S0".into()), ("SD_LABEL".into(), "QV4S0".into()), ("SD_PLACEHOLDER".into(), "QV5S0".into()), ("SD_SEARCH".into(), "QV6S0".into()), ("SD_WORDS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3 | QV7S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(staff_directory().names(vec!["Ms Lund".into(), "Mr Berg".into()]).roles(vec!["Maths · B12".into(), "Science · Lab 2".into()]).departments(vec!["Maths".into(), "Science".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(staff_directory().names(vec!["Ms Lund".into(), "Mr Berg".into()]).roles(vec!["Maths · B12".into(), "Science · Lab 2".into()]).departments(vec!["Maths".into(), "Science".into()])))
}

#[test]
fn staff_directory_overrides_copy() {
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
