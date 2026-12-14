//! 0728 PickPathMap: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{pick_path_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pick_path_map().stops(vec!["A-01".into(), "C-04".into()]).points(vec![vec![2.0, 4.0], vec![18.0, 9.0]]).on_select(move |i: &u32| said.set(format!("stop {i}").into()))))
}

#[test]
fn pick_path_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:C-04").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:stop 1").unwrap(), "missing {}; on screen: {:?}", "text:said:stop 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PH_EMPTY".into(), "QV0S0".into()), ("PH_MAP".into(), "QV1S0".into()), ("PH_NAMES".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("PH_ORDER".into(), "QV3S0".into()), ("PH_READINGS".into(), "QV4S0".into()), ("PH_SERIES".into(), "QV5S0".into()), ("PH_UNITS".into(), "QV6S0 | QV6S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pick_path_map().stops(vec!["A-01".into(), "C-04".into()]).points(vec![vec![2.0, 4.0], vec![18.0, 9.0]]).on_select(move |i: &u32| said.set(format!("stop {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pick_path_map().stops(vec!["A-01".into(), "C-04".into()]).points(vec![vec![2.0, 4.0], vec![18.0, 9.0]]).on_select(move |i: &u32| said.set(format!("stop {i}").into()))))
}

#[test]
fn pick_path_map_overrides_copy() {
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
