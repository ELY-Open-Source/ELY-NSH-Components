//! 0999 AnnouncementComposer: generated from compose; renders and answers its checks.

use ely_nsh_education::{announcement_composer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(announcement_composer().classes(vec!["7A".into(), "7B".into()])))
}

#[test]
fn announcement_composer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:7B").unwrap(), "missing {}; on screen: {:?}", "text:7B", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AM_CLASSES".into(), "QV0S0".into()), ("AM_COUNT".into(), "QV1S0 {n}".into()), ("AM_DATE_KEYS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("AM_HEADLINE".into(), "QV3S0".into()), ("AM_HEADLINE_HINT".into(), "QV4S0".into()), ("AM_MONTHS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 | QV5S5 | QV5S6 | QV5S7 | QV5S8 | QV5S9 | QV5S10 | QV5S11".into()), ("AM_MORE".into(), "QV6S0".into()), ("AM_MORE_KEYS".into(), "QV7S0 | QV7S1".into()), ("AM_OFF".into(), "QV8S0".into()), ("AM_ON".into(), "QV9S0".into()), ("AM_PIN".into(), "QV10S0".into()), ("AM_POST".into(), "QV11S0".into()), ("AM_TEXT".into(), "QV12S0".into()), ("AM_TEXT_HINT".into(), "QV13S0".into()), ("AM_TOOLS".into(), "QV14S0 | QV14S1 | QV14S2 | QV14S3 | QV14S4 | QV14S5 | QV14S6 | QV14S7 | QV14S8 | QV14S9".into()), ("AM_TOOL_NAMES".into(), "QV15S0 | QV15S1 | QV15S2 | QV15S3 | QV15S4 | QV15S5 | QV15S6 | QV15S7 | QV15S8 | QV15S9".into()), ("AM_WEEKDAYS".into(), "QV16S0 | QV16S1 | QV16S2 | QV16S3 | QV16S4 | QV16S5 | QV16S6".into()), ("AM_WHEN".into(), "QV17S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(announcement_composer().classes(vec!["7A".into(), "7B".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(announcement_composer().classes(vec!["7A".into(), "7B".into()])))
}

#[test]
fn announcement_composer_overrides_copy() {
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
