//! 1014 TranscriptView: generated from compose; renders and answers its checks.

use ely_nsh_education::{transcript_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transcript_view().terms(vec!["Fall 25".into(), "Spring 26".into()]).courses(vec![vec![vec!["BIO 101".into(), "Biology".into(), "4".into(), "A".into()]], vec![vec!["CHEM 110".into(), "Chemistry".into(), "4".into(), "B+".into()]]])))
}

#[test]
fn transcript_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Biology").unwrap(), "missing {}; on screen: {:?}", "text:Biology", app.screen().texts());
    app.press("text:SPRING 26").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Chemistry").unwrap(), "missing {}; on screen: {:?}", "text:Chemistry", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TV_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("TV_DOWNLOAD".into(), "QV1S0".into()), ("TV_EMPTY".into(), "QV2S0".into()), ("TV_FIGURES".into(), "QV3S0".into()), ("TV_ITEMS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("TV_LABEL".into(), "QV5S0".into()), ("TV_SORT".into(), "QV6S0 {column}".into()), ("TV_TERMS".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transcript_view().terms(vec!["Fall 25".into(), "Spring 26".into()]).courses(vec![vec![vec!["BIO 101".into(), "Biology".into(), "4".into(), "A".into()]], vec![vec!["CHEM 110".into(), "Chemistry".into(), "4".into(), "B+".into()]]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transcript_view().terms(vec!["Fall 25".into(), "Spring 26".into()]).courses(vec![vec![vec!["BIO 101".into(), "Biology".into(), "4".into(), "A".into()]], vec![vec!["CHEM 110".into(), "Chemistry".into(), "4".into(), "B+".into()]]])))
}

#[test]
fn transcript_view_overrides_copy() {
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
