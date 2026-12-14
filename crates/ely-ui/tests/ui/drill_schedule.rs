//! 2467 DrillSchedule: generated from compose; renders and answers its checks.

use ely_nsh_gov::{drill_schedule};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(drill_schedule().drills(vec![vec!["2026-12-12".into(), "10:00".into(), "11:30".into(), "Fire drill".into(), "City Hall".into()]]).on_select(move |i: &u32| said.set(format!("drill {i}").into())))))
}

#[test]
fn drill_schedule_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Fire drill$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:drill 0").unwrap(), "missing {}; on screen: {:?}", "text:said:drill 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DS_AGENDA".into(), "QV0S0".into()), ("DS_COUNT".into(), "QV1S0 {n}".into()), ("DS_MONTHS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5 | QV2S6 | QV2S7 | QV2S8 | QV2S9 | QV2S10 | QV2S11".into()), ("DS_NONE".into(), "QV3S0".into()), ("DS_PLAN".into(), "QV4S0".into()), ("DS_TITLE".into(), "QV5S0".into()), ("DS_TODAY".into(), "QV6S0".into()), ("DS_WEEKDAYS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3 | QV7S4 | QV7S5 | QV7S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(drill_schedule().drills(vec![vec!["2026-12-12".into(), "10:00".into(), "11:30".into(), "Fire drill".into(), "City Hall".into()]]).on_select(move |i: &u32| said.set(format!("drill {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(drill_schedule().drills(vec![vec!["2026-12-12".into(), "10:00".into(), "11:30".into(), "Fire drill".into(), "City Hall".into()]]).on_select(move |i: &u32| said.set(format!("drill {i}").into())))))
}

#[test]
fn drill_schedule_overrides_copy() {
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
