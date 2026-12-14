//! 1016 CampusMap: generated from compose; renders and answers its checks.

use ely_nsh_education::{campus_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(campus_map().places(vec!["Library".into(), "Gym".into()]).kinds(vec!["Buildings".into(), "Sport".into()]).notes(vec!["08:00–22:00 · Main square".into(), "06:00–21:00 · East gate".into()])))
}

#[test]
fn campus_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:GYM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:06:00–21:00 · East gate").unwrap(), "missing {}; on screen: {:?}", "text:06:00–21:00 · East gate", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CM_CLEAR".into(), "QV0S0".into()), ("CM_EMPTY".into(), "QV1S0".into()), ("CM_KINDS".into(), "QV2S0".into()), ("CM_LABEL".into(), "QV3S0".into()), ("CM_NO_PLAN".into(), "QV4S0".into()), ("CM_PICK".into(), "QV5S0".into()), ("CM_PLACEHOLDER".into(), "QV6S0".into()), ("CM_PLAN".into(), "QV7S0".into()), ("CM_SEARCH".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(campus_map().places(vec!["Library".into(), "Gym".into()]).kinds(vec!["Buildings".into(), "Sport".into()]).notes(vec!["08:00–22:00 · Main square".into(), "06:00–21:00 · East gate".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(campus_map().places(vec!["Library".into(), "Gym".into()]).kinds(vec!["Buildings".into(), "Sport".into()]).notes(vec!["08:00–22:00 · Main square".into(), "06:00–21:00 · East gate".into()])))
}

#[test]
fn campus_map_overrides_copy() {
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
