//! 1231 ConnectionManager: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{connection_manager};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(connection_manager().names(vec!["prod".into(), "local".into()]).hosts(vec!["db:5432".into(), "localhost:5432".into()]).states(vec![0, 1]).on_connect(move |i: &u32| said.set(format!("conn {i}").into())))))
}

#[test]
fn connection_manager_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CONNECT >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:conn 1").unwrap(), "missing {}; on screen: {:?}", "text:said:conn 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CN_CONNECT".into(), "QV0S0".into()), ("CN_COUNT".into(), "QV1S0 {n}".into()), ("CN_HOST".into(), "QV2S0".into()), ("CN_HOST_HINT".into(), "QV3S0".into()), ("CN_NAME".into(), "QV4S0".into()), ("CN_NAME_HINT".into(), "QV5S0".into()), ("CN_NEW".into(), "QV6S0".into()), ("CN_STATES".into(), "QV7S0 | QV7S1 | QV7S2".into()), ("CN_TEST".into(), "QV8S0".into()), ("CN_TITLE".into(), "QV9S0".into()), ("CN_USER".into(), "QV10S0".into()), ("CN_USER_HINT".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(connection_manager().names(vec!["prod".into(), "local".into()]).hosts(vec!["db:5432".into(), "localhost:5432".into()]).states(vec![0, 1]).on_connect(move |i: &u32| said.set(format!("conn {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(connection_manager().names(vec!["prod".into(), "local".into()]).hosts(vec!["db:5432".into(), "localhost:5432".into()]).states(vec![0, 1]).on_connect(move |i: &u32| said.set(format!("conn {i}").into())))))
}

#[test]
fn connection_manager_overrides_copy() {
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
