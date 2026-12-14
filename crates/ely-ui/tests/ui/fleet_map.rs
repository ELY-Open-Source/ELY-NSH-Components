//! 0764 FleetMap: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{fleet_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fleet_map().vehicles(vec!["TRK 12".into(), "VAN 3".into()]).states(vec![0, 1]).places(vec![vec![1.0, 2.0], vec![3.0, 1.0]])))
}

#[test]
fn fleet_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:TRK 12").unwrap(), "missing {}; on screen: {:?}", "text:TRK 12", app.screen().texts());
    assert!(!app.screen().matches("text:VAN 3").unwrap(), "still shows {}; on screen: {:?}", "text:VAN 3", app.screen().texts());
    app.press("text:IDLE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:VAN 3").unwrap(), "missing {}; on screen: {:?}", "text:VAN 3", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FM_EMPTY".into(), "QV0S0".into()), ("FM_LIST".into(), "QV1S0".into()), ("FM_MAP".into(), "QV2S0".into()), ("FM_STATES".into(), "QV3S0".into()), ("FM_STATE_NAMES".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("FM_UNITS".into(), "QV5S0 | QV5S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fleet_map().vehicles(vec!["TRK 12".into(), "VAN 3".into()]).states(vec![0, 1]).places(vec![vec![1.0, 2.0], vec![3.0, 1.0]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fleet_map().vehicles(vec!["TRK 12".into(), "VAN 3".into()]).states(vec![0, 1]).places(vec![vec![1.0, 2.0], vec![3.0, 1.0]])))
}

#[test]
fn fleet_map_overrides_copy() {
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
