//! 1217 ResponseViewer: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{response_viewer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(response_viewer().status(404).millis(42.0).bytes(2048.0).body("{\"error\": \"none\"}").headers(vec!["Content-Type: application/json".into()]))))
}

#[test]
fn response_viewer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:404").unwrap(), "missing {}; on screen: {:?}", "text:404", app.screen().texts());
    app.press("text:HEADERS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:application/json").unwrap(), "missing {}; on screen: {:?}", "text:application/json", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RE_BODY".into(), "QV0S0".into()), ("RE_COLLAPSE".into(), "QV1S0".into()), ("RE_COPIED".into(), "QV2S0".into()), ("RE_COPY".into(), "QV3S0".into()), ("RE_EXPAND".into(), "QV4S0".into()), ("RE_KB".into(), "QV5S0 {n}".into()), ("RE_MS".into(), "QV6S0 {n}".into()), ("RE_SHOW".into(), "QV7S0".into()), ("RE_STATS".into(), "QV8S0".into()), ("RE_STAT_NAMES".into(), "QV9S0 | QV9S1".into()), ("RE_TABS".into(), "QV10S0 | QV10S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(response_viewer().status(404).millis(42.0).bytes(2048.0).body("{\"error\": \"none\"}").headers(vec!["Content-Type: application/json".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(response_viewer().status(404).millis(42.0).bytes(2048.0).body("{\"error\": \"none\"}").headers(vec!["Content-Type: application/json".into()]))))
}

#[test]
fn response_viewer_overrides_copy() {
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
