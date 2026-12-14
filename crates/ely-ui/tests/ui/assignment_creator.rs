//! 0994 AssignmentCreator: generated from compose; renders and answers its checks.

use ely_nsh_education::{assignment_creator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(assignment_creator().classes(vec!["7B".into()])))
}

#[test]
fn assignment_creator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ASSIGN NOW").unwrap(), "missing {}; on screen: {:?}", "text:ASSIGN NOW", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AN_ASSIGN".into(), "QV0S0".into()), ("AN_CLASSES".into(), "QV1S0".into()), ("AN_CLASSES_HINT".into(), "QV2S0".into()), ("AN_CLEAR".into(), "QV3S0".into()), ("AN_COUNT".into(), "QV4S0 {n}".into()), ("AN_DATE_KEYS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("AN_DUE".into(), "QV6S0".into()), ("AN_HANDIN".into(), "QV7S0".into()), ("AN_HANDIN_KINDS".into(), "QV8S0 | QV8S1 | QV8S2".into()), ("AN_INSTRUCTIONS".into(), "QV9S0".into()), ("AN_INSTRUCTIONS_HINT".into(), "QV10S0".into()), ("AN_LATE".into(), "QV11S0".into()), ("AN_LATE_HINT".into(), "QV12S0".into()), ("AN_MONTHS".into(), "QV13S0 | QV13S1 | QV13S2 | QV13S3 | QV13S4 | QV13S5 | QV13S6 | QV13S7 | QV13S8 | QV13S9 | QV13S10 | QV13S11".into()), ("AN_MORE".into(), "QV14S0".into()), ("AN_MORE_KEYS".into(), "QV15S0 | QV15S1".into()), ("AN_OFF".into(), "QV16S0".into()), ("AN_ON".into(), "QV17S0".into()), ("AN_POINTS".into(), "QV18S0".into()), ("AN_REMOVE".into(), "QV19S0 {item}".into()), ("AN_TITLE".into(), "QV20S0".into()), ("AN_TITLE_HINT".into(), "QV21S0".into()), ("AN_TOOLS".into(), "QV22S0 | QV22S1 | QV22S2 | QV22S3 | QV22S4 | QV22S5 | QV22S6 | QV22S7 | QV22S8 | QV22S9".into()), ("AN_TOOL_NAMES".into(), "QV23S0 | QV23S1 | QV23S2 | QV23S3 | QV23S4 | QV23S5 | QV23S6 | QV23S7 | QV23S8 | QV23S9".into()), ("AN_WEEKDAYS".into(), "QV24S0 | QV24S1 | QV24S2 | QV24S3 | QV24S4 | QV24S5 | QV24S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(assignment_creator().classes(vec!["7B".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(assignment_creator().classes(vec!["7B".into()])))
}

#[test]
fn assignment_creator_overrides_copy() {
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
