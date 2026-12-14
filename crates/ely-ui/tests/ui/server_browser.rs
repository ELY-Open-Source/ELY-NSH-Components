//! 2136 ServerBrowser: generated from compose; renders and answers its checks.

use ely_nsh_game::{server_browser};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(server_browser().rows(vec![vec!["Dock EU".into(), "Dock".into(), "8/16".into(), "24".into()]]).on_refresh(move || said.set("refresh".into())))))
}

#[test]
fn server_browser_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Refresh server list").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:refresh").unwrap(), "missing {}; on screen: {:?}", "text:said:refresh", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SV_CLEAR".into(), "QV0S0".into()), ("SV_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("SV_EMPTY".into(), "QV2S0".into()), ("SV_FILTERS".into(), "QV3S0".into()), ("SV_FILTER_NAMES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("SV_HINT".into(), "QV5S0".into()), ("SV_JOIN".into(), "QV6S0".into()), ("SV_REFRESH".into(), "QV7S0".into()), ("SV_SEARCH".into(), "QV8S0".into()), ("SV_SORT".into(), "QV9S0 {column}".into()), ("SV_TITLE".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(server_browser().rows(vec![vec!["Dock EU".into(), "Dock".into(), "8/16".into(), "24".into()]]).on_refresh(move || said.set("refresh".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(server_browser().rows(vec![vec!["Dock EU".into(), "Dock".into(), "8/16".into(), "24".into()]]).on_refresh(move || said.set("refresh".into())))))
}

#[test]
fn server_browser_overrides_copy() {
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
