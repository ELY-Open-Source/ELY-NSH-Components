//! 2498 CheckpointList: generated from compose; renders and answers its checks.

use ely_nsh_gov::{checkpoint_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(checkpoint_list().checkpoints(vec!["North toll".into(), "Bridge east".into()]).roads(vec!["G4".into(), "Ring Rd".into()]).open(vec![0]).checked(vec![320, 0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn checkpoint_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CLOSED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:/^North toll$/i").unwrap(), "still shows {}; on screen: {:?}", "text:/^North toll$/i", app.screen().texts());
    app.press("text:/^Bridge east$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("KP_FILTERS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("KP_META".into(), "QV1S0 {road} {n}".into()), ("KP_SHOW".into(), "QV2S0".into()), ("KP_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(checkpoint_list().checkpoints(vec!["North toll".into(), "Bridge east".into()]).roads(vec!["G4".into(), "Ring Rd".into()]).open(vec![0]).checked(vec![320, 0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(checkpoint_list().checkpoints(vec!["North toll".into(), "Bridge east".into()]).roads(vec!["G4".into(), "Ring Rd".into()]).open(vec![0]).checked(vec![320, 0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn checkpoint_list_overrides_copy() {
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
