//! 1007 TimetableGrid: generated from compose; renders and answers its checks.

use ely_nsh_education::{timetable_grid};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(timetable_grid().classes(vec!["7A".into(), "7B".into()]).periods(vec!["1 · 08:30".into()]).cells(vec![vec![vec!["Maths 12".into()]], vec![vec!["Art 3".into()]]]).on_select(move |i: &u32| said.set(format!("period {i}").into()))))
}

#[test]
fn timetable_grid_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Maths 12").unwrap(), "missing {}; on screen: {:?}", "text:Maths 12", app.screen().texts());
    app.press("text:Maths 12").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:period 0").unwrap(), "missing {}; on screen: {:?}", "text:said:period 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TT_CHOOSE".into(), "QV0S0".into()), ("TT_CLASS".into(), "QV1S0".into()), ("TT_COLUMNS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5".into()), ("TT_DAYS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4".into()), ("TT_EMPTY".into(), "QV4S0".into()), ("TT_LABEL".into(), "QV5S0".into()), ("TT_PICK".into(), "QV6S0".into()), ("TT_SORT".into(), "QV7S0 {column}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(timetable_grid().classes(vec!["7A".into(), "7B".into()]).periods(vec!["1 · 08:30".into()]).cells(vec![vec![vec!["Maths 12".into()]], vec![vec!["Art 3".into()]]]).on_select(move |i: &u32| said.set(format!("period {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(timetable_grid().classes(vec!["7A".into(), "7B".into()]).periods(vec!["1 · 08:30".into()]).cells(vec![vec![vec!["Maths 12".into()]], vec![vec!["Art 3".into()]]]).on_select(move |i: &u32| said.set(format!("period {i}").into()))))
}

#[test]
fn timetable_grid_overrides_copy() {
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
