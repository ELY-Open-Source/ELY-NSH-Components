//! 2215 ChecklistInspection: generated from compose; renders and answers its checks.

use ely_nsh_industry::{ChecklistInspectionEvent, checklist_inspection};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(checklist_inspection().asset("P-101A").items(vec!["No leaks".into(), "Guard on".into()]).hints(vec!["".into(), "".into()]).on_file(move |e: &ChecklistInspectionEvent| { let ChecklistInspectionEvent::File(p, _) = e; said.set(format!("file {}", p.len()).into()) }))))
}

#[test]
fn checklist_inspection_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:No leaks").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:file 1").unwrap(), "missing {}; on screen: {:?}", "text:said:file 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CI_CHECKS".into(), "QV0S0".into()), ("CI_DONE".into(), "QV1S0 {n} {total}".into()), ("CI_FILE".into(), "QV2S0".into()), ("CI_REMARK".into(), "QV3S0".into()), ("CI_REMARK_HINT".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(checklist_inspection().asset("P-101A").items(vec!["No leaks".into(), "Guard on".into()]).hints(vec!["".into(), "".into()]).on_file(move |e: &ChecklistInspectionEvent| { let ChecklistInspectionEvent::File(p, _) = e; said.set(format!("file {}", p.len()).into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(checklist_inspection().asset("P-101A").items(vec!["No leaks".into(), "Guard on".into()]).hints(vec!["".into(), "".into()]).on_file(move |e: &ChecklistInspectionEvent| { let ChecklistInspectionEvent::File(p, _) = e; said.set(format!("file {}", p.len()).into()) }))))
}

#[test]
fn checklist_inspection_overrides_copy() {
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
