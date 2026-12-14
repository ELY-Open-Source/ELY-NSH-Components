//! 1023 ClubDirectory: generated from compose; renders and answers its checks.

use ely_nsh_education::{club_directory};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(club_directory().clubs(vec!["Chess".into(), "Robotics".into()]).kinds(vec!["Games".into(), "STEM".into()]).meets(vec!["Tue 15:30".into(), "Thu 15:30".into()]).blurbs(vec!["Play and learn openings.".into(), "Build a rover.".into()])))
}

#[test]
fn club_directory_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:STEM").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:ROBOTICS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Build a rover.").unwrap(), "missing {}; on screen: {:?}", "text:Build a rover.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CD_EMPTY".into(), "QV0S0".into()), ("CD_JOIN".into(), "QV1S0".into()), ("CD_KIND".into(), "QV2S0".into()), ("CD_LABEL".into(), "QV3S0".into()), ("CD_MEMBERS".into(), "QV4S0".into()), ("CD_MORE".into(), "QV5S0 {n}".into()), ("CD_OVERFLOW".into(), "QV6S0 {n}".into()), ("CD_PICK".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(club_directory().clubs(vec!["Chess".into(), "Robotics".into()]).kinds(vec!["Games".into(), "STEM".into()]).meets(vec!["Tue 15:30".into(), "Thu 15:30".into()]).blurbs(vec!["Play and learn openings.".into(), "Build a rover.".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(club_directory().clubs(vec!["Chess".into(), "Robotics".into()]).kinds(vec!["Games".into(), "STEM".into()]).meets(vec!["Tue 15:30".into(), "Thu 15:30".into()]).blurbs(vec!["Play and learn openings.".into(), "Build a rover.".into()])))
}

#[test]
fn club_directory_overrides_copy() {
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
