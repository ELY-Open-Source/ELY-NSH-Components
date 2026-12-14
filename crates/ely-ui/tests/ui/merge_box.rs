//! 1170 MergeBox: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{merge_box};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(merge_box().checks(vec!["Build".into()]).states(vec![0]).on_merge(move |e: &ely_nsh_devtools::MergeBoxEvent| { let ely_nsh_devtools::MergeBoxEvent::Merge(m, d) = e; said.set(format!("merge {m} {d}").into()) }))))
}

#[test]
fn merge_box_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:READY TO MERGE").unwrap(), "missing {}; on screen: {:?}", "text:READY TO MERGE", app.screen().texts());
    app.press("text:MERGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:merge 0 true").unwrap(), "missing {}; on screen: {:?}", "text:said:merge 0 true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MB_CHECKS".into(), "QV0S0".into()), ("MB_DELETE".into(), "QV1S0".into()), ("MB_METHODS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("MB_MORE".into(), "QV3S0".into()), ("MB_NO_CHECKS".into(), "QV4S0".into()), ("MB_PASSING".into(), "QV5S0 {n} {total}".into()), ("MB_STATES".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("MB_TITLE".into(), "QV7S0".into()), ("MB_VERDICTS".into(), "QV8S0 | QV8S1 | QV8S2".into()), ("MB_VERDICT_BODIES".into(), "QV9S0 | QV9S1 | QV9S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(merge_box().checks(vec!["Build".into()]).states(vec![0]).on_merge(move |e: &ely_nsh_devtools::MergeBoxEvent| { let ely_nsh_devtools::MergeBoxEvent::Merge(m, d) = e; said.set(format!("merge {m} {d}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(merge_box().checks(vec!["Build".into()]).states(vec![0]).on_merge(move |e: &ely_nsh_devtools::MergeBoxEvent| { let ely_nsh_devtools::MergeBoxEvent::Merge(m, d) = e; said.set(format!("merge {m} {d}").into()) }))))
}

#[test]
fn merge_box_overrides_copy() {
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
