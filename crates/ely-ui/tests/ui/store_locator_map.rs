//! 0622 StoreLocatorMap: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{store_locator_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(store_locator_map().names(vec!["PIER 4".into()]).points(vec![vec![3.0, 4.0]]).hours(vec!["9-21".into()]).addresses(vec!["4 PIER RD".into()]).on_pick(move |i: &u32| said.set(format!("pick {i}").into()))))
}

#[test]
fn store_locator_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:9-21").unwrap(), "missing {}; on screen: {:?}", "text:9-21", app.screen().texts());
    app.press("text:PIER 4").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick 0").unwrap(), "missing {}; on screen: {:?}", "text:said:pick 0", app.screen().texts());
    assert!(app.screen().matches("text:4 PIER RD").unwrap(), "missing {}; on screen: {:?}", "text:4 PIER RD", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SL_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("SL_EMPTY".into(), "QV1S0".into()), ("SL_HINT".into(), "QV2S0".into()), ("SL_KM".into(), "QV3S0 {km}".into()), ("SL_MAP".into(), "QV4S0".into()), ("SL_SERIES".into(), "QV5S0".into()), ("SL_TABLE".into(), "QV6S0".into()), ("SL_TERMS".into(), "QV7S0 | QV7S1".into()), ("SL_UNITS".into(), "QV8S0 | QV8S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(store_locator_map().names(vec!["PIER 4".into()]).points(vec![vec![3.0, 4.0]]).hours(vec!["9-21".into()]).addresses(vec!["4 PIER RD".into()]).on_pick(move |i: &u32| said.set(format!("pick {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(store_locator_map().names(vec!["PIER 4".into()]).points(vec![vec![3.0, 4.0]]).hours(vec!["9-21".into()]).addresses(vec!["4 PIER RD".into()]).on_pick(move |i: &u32| said.set(format!("pick {i}").into()))))
}

#[test]
fn store_locator_map_overrides_copy() {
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
