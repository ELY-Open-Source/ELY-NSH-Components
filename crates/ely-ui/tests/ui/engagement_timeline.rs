//! 1041 EngagementTimeline: generated from compose; renders and answers its checks.

use ely_nsh_education::{engagement_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(engagement_timeline().milestones(vec!["Term starts".into(), "Mid-terms".into()]).dates(vec!["1 Sep".into(), "20 Oct".into()]).notes(vec!["Peak".into(), "Dip after".into()])))
}

#[test]
fn engagement_timeline_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:MID-TERMS").unwrap(), "missing {}; on screen: {:?}", "text:MID-TERMS", app.screen().texts());
    assert!(app.screen().matches("text:20 Oct").unwrap(), "missing {}; on screen: {:?}", "text:20 Oct", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EG_ACTIVE".into(), "QV0S0".into()), ("EG_CHOSEN".into(), "QV1S0".into()), ("EG_MILESTONES".into(), "QV2S0".into()), ("EG_SERIES".into(), "QV3S0".into()), ("EG_UNIT".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(engagement_timeline().milestones(vec!["Term starts".into(), "Mid-terms".into()]).dates(vec!["1 Sep".into(), "20 Oct".into()]).notes(vec!["Peak".into(), "Dip after".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(engagement_timeline().milestones(vec!["Term starts".into(), "Mid-terms".into()]).dates(vec!["1 Sep".into(), "20 Oct".into()]).notes(vec!["Peak".into(), "Dip after".into()])))
}

#[test]
fn engagement_timeline_overrides_copy() {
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
