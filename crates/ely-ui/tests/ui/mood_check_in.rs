//! 0923 MoodCheckIn: generated from compose; renders and answers its checks.

use ely_nsh_medical::{mood_check_in};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(mood_check_in().week(vec![3.0, 4.0]).factors(vec!["SLEEP".into()])))
}

#[test]
fn mood_check_in_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:HOW DO YOU FEEL TODAY?").unwrap(), "missing {}; on screen: {:?}", "text:HOW DO YOU FEEL TODAY?", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MD_ANCHORS".into(), "QV0S0 | QV0S1".into()), ("MD_ENERGY".into(), "QV1S0".into()), ("MD_ENERGY_FMT".into(), "QV2S0 {value}".into()), ("MD_QUESTION".into(), "QV3S0".into()), ("MD_SAVE".into(), "QV4S0".into()), ("MD_WEEK".into(), "QV5S0".into()), ("MD_WHY".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(mood_check_in().week(vec![3.0, 4.0]).factors(vec!["SLEEP".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(mood_check_in().week(vec![3.0, 4.0]).factors(vec!["SLEEP".into()])))
}

#[test]
fn mood_check_in_overrides_copy() {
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
