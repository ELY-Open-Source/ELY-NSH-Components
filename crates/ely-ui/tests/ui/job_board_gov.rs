//! 2519 JobBoardGov: generated from compose; renders and answers its checks.

use ely_nsh_gov::{job_board_gov};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(job_board_gov().sectors(vec!["Care".into(), "Transport".into()]).jobs(vec![vec!["Care aide".into()], vec!["Bus driver".into()]]).groups(vec![0, 1]).on_apply(move |i: &u32| said.set(format!("apply {i}").into())))))
}

#[test]
fn job_board_gov_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Bus driver$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:APPLY NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:apply 1").unwrap(), "missing {}; on screen: {:?}", "text:said:apply 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("JB_APPLY".into(), "QV0S0".into()), ("JB_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("JB_JOBS".into(), "QV2S0".into()), ("JB_NONE".into(), "QV3S0".into()), ("JB_SECTORS".into(), "QV4S0".into()), ("JB_SORT".into(), "QV5S0 {column}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(job_board_gov().sectors(vec!["Care".into(), "Transport".into()]).jobs(vec![vec!["Care aide".into()], vec!["Bus driver".into()]]).groups(vec![0, 1]).on_apply(move |i: &u32| said.set(format!("apply {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(job_board_gov().sectors(vec!["Care".into(), "Transport".into()]).jobs(vec![vec!["Care aide".into()], vec!["Bus driver".into()]]).groups(vec![0, 1]).on_apply(move |i: &u32| said.set(format!("apply {i}").into())))))
}

#[test]
fn job_board_gov_overrides_copy() {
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
