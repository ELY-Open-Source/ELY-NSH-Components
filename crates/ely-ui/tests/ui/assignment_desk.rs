//! 2055 AssignmentDesk: generated from compose; renders and answers its checks.

use ely_nsh_media::{assignment_desk};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(assignment_desk().stories(vec!["Port".into()]).stages(vec![0]).on_pitch(move || said.set("pitch".into())))))
}

#[test]
fn assignment_desk_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NEW PITCH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pitch").unwrap(), "missing {}; on screen: {:?}", "text:said:pitch", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AJ_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("AJ_EMPTY".into(), "QV1S0".into()), ("AJ_LABEL".into(), "QV2S0".into()), ("AJ_PITCH".into(), "QV3S0".into()), ("AJ_SHIFT".into(), "QV4S0 {card} {column}".into()), ("AJ_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(assignment_desk().stories(vec!["Port".into()]).stages(vec![0]).on_pitch(move || said.set("pitch".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(assignment_desk().stories(vec!["Port".into()]).stages(vec![0]).on_pitch(move || said.set("pitch".into())))))
}

#[test]
fn assignment_desk_overrides_copy() {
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
