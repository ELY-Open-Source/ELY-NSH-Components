//! 0766 DriverRoster: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{driver_roster};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(driver_roster().names(vec!["ANA LUND".into()]).statuses(vec![0]).rows(vec![vec!["ANA LUND".into(), "06-14".into(), "TRK 12".into(), "5.5 H".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn driver_roster_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:5.5 H").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DR_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("DR_EMPTY".into(), "QV1S0".into()), ("DR_ON_SHIFT".into(), "QV2S0".into()), ("DR_TABLE".into(), "QV3S0".into()), ("DR_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 {n} | QV4S5 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(driver_roster().names(vec!["ANA LUND".into()]).statuses(vec![0]).rows(vec![vec!["ANA LUND".into(), "06-14".into(), "TRK 12".into(), "5.5 H".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(driver_roster().names(vec!["ANA LUND".into()]).statuses(vec![0]).rows(vec![vec!["ANA LUND".into(), "06-14".into(), "TRK 12".into(), "5.5 H".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn driver_roster_overrides_copy() {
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
