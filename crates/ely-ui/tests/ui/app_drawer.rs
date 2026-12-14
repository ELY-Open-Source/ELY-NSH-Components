//! 1671 AppDrawer: generated from compose; renders and answers its checks.

use ely_nsh_car::{app_drawer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(app_drawer().open(true).apps(vec!["Weather".into(), "Music".into()])))
}

#[test]
fn app_drawer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/weather/i").unwrap(), "missing {}; on screen: {:?}", "text:/weather/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AD_CLEAR".into(), "QV0S0".into()), ("AD_CLOSE".into(), "QV1S0".into()), ("AD_EMPTY".into(), "QV2S0".into()), ("AD_GRAB".into(), "QV3S0".into()), ("AD_PLACEHOLDER".into(), "QV4S0".into()), ("AD_SEARCH".into(), "QV5S0".into()), ("AD_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(app_drawer().open(true).apps(vec!["Weather".into(), "Music".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(app_drawer().open(true).apps(vec!["Weather".into(), "Music".into()])))
}

#[test]
fn app_drawer_overrides_copy() {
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
