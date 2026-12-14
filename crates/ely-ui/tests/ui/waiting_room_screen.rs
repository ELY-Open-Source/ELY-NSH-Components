//! 0847 WaitingRoomScreen: generated from compose; renders and answers its checks.

use ely_nsh_medical::{waiting_room_screen};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(waiting_room_screen().calls(vec!["A12 ROOM 3".into()]).rows(vec![vec!["A13".into(), "ROOM 2".into(), "Next".into()]])))
}

#[test]
fn waiting_room_screen_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:A13").unwrap(), "missing {}; on screen: {:?}", "text:A13", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WR_CALLED".into(), "QV0S0".into()), ("WR_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("WR_EMPTY".into(), "QV2S0".into()), ("WR_QUEUE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(waiting_room_screen().calls(vec!["A12 ROOM 3".into()]).rows(vec![vec!["A13".into(), "ROOM 2".into(), "Next".into()]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(waiting_room_screen().calls(vec!["A12 ROOM 3".into()]).rows(vec![vec!["A13".into(), "ROOM 2".into(), "Next".into()]])))
}

#[test]
fn waiting_room_screen_overrides_copy() {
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
