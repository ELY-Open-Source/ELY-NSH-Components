//! 0736 CrossDockBoard: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{cross_dock_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cross_dock_board().nodes(vec!["IN 1".into(), "OUT 4".into()]).links(vec![vec![0.0, 1.0, 6.0]]).rows(vec![vec!["PAL-12".into(), "IN 1".into(), "OUT 4".into(), "11:40".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn cross_dock_board_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PAL-12").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("XD_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("XD_EMPTY".into(), "QV1S0".into()), ("XD_FLOWS".into(), "QV2S0".into()), ("XD_TABLE".into(), "QV3S0".into()), ("XD_UNIT".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cross_dock_board().nodes(vec!["IN 1".into(), "OUT 4".into()]).links(vec![vec![0.0, 1.0, 6.0]]).rows(vec![vec!["PAL-12".into(), "IN 1".into(), "OUT 4".into(), "11:40".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cross_dock_board().nodes(vec!["IN 1".into(), "OUT 4".into()]).links(vec![vec![0.0, 1.0, 6.0]]).rows(vec![vec!["PAL-12".into(), "IN 1".into(), "OUT 4".into(), "11:40".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn cross_dock_board_overrides_copy() {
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
