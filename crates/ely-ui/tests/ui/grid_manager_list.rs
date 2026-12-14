//! 2439 GridManagerList: generated from compose; renders and answers its checks.

use ely_nsh_gov::{grid_manager_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(grid_manager_list().names(vec!["Zhou Min".into()]).grids(vec!["Grid 12".into()]).states(vec![1]).cases(vec![3]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn grid_manager_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Grid 12$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Grid 12$/i", app.screen().texts());
    assert!(app.screen().matches("text:At a case").unwrap(), "missing {}; on screen: {:?}", "text:At a case", app.screen().texts());
    app.press("text:/^Grid 12$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GM_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("GM_MORE".into(), "QV1S0 {n}".into()), ("GM_NONE".into(), "QV2S0".into()), ("GM_ON_DUTY".into(), "QV3S0".into()), ("GM_OVERFLOW".into(), "QV4S0 {n}".into()), ("GM_SORT".into(), "QV5S0 {column}".into()), ("GM_STATES".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("GM_TABLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(grid_manager_list().names(vec!["Zhou Min".into()]).grids(vec!["Grid 12".into()]).states(vec![1]).cases(vec![3]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(grid_manager_list().names(vec!["Zhou Min".into()]).grids(vec!["Grid 12".into()]).states(vec![1]).cases(vec![3]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn grid_manager_list_overrides_copy() {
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
