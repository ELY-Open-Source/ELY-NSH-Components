//! 0788 LockerMap: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{locker_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(locker_map().lockers(vec!["STORGATA".into(), "GRØNLAND".into()]).places(vec![vec![0.2, 0.1], vec![1.0, -0.4]]).on_choose(move |i: &u32| said.set(format!("choose {i}").into()))))
}

#[test]
fn locker_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:GRØNLAND").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SELECT LOCKER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:choose 1").unwrap(), "missing {}; on screen: {:?}", "text:said:choose 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LX_CHOOSE".into(), "QV0S0".into()), ("LX_MAP".into(), "QV1S0".into()), ("LX_PICK".into(), "QV2S0".into()), ("LX_SERIES".into(), "QV3S0 | QV3S1".into()), ("LX_UNITS".into(), "QV4S0 | QV4S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(locker_map().lockers(vec!["STORGATA".into(), "GRØNLAND".into()]).places(vec![vec![0.2, 0.1], vec![1.0, -0.4]]).on_choose(move |i: &u32| said.set(format!("choose {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(locker_map().lockers(vec!["STORGATA".into(), "GRØNLAND".into()]).places(vec![vec![0.2, 0.1], vec![1.0, -0.4]]).on_choose(move |i: &u32| said.set(format!("choose {i}").into()))))
}

#[test]
fn locker_map_overrides_copy() {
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
