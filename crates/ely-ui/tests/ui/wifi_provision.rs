//! 1599 WifiProvision: generated from compose; renders and answers its checks.

use ely_nsh_home::{wifi_provision};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wifi_provision().networks(vec!["Maple-5G".into()]).bars(3).on_connect(move |_: &String| said.set("connect".into())))))
}

#[test]
fn wifi_provision_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CONNECT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:connect").unwrap(), "missing {}; on screen: {:?}", "text:said:connect", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WF_BARS".into(), "QV0S0 | QV0S1 {bars} {total}".into()), ("WF_CONNECT".into(), "QV1S0".into()), ("WF_HINT".into(), "QV2S0".into()), ("WF_NETWORK".into(), "QV3S0".into()), ("WF_PASSWORD".into(), "QV4S0".into()), ("WF_PICK".into(), "QV5S0".into()), ("WF_REVEAL".into(), "QV6S0".into()), ("WF_SIGNAL".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wifi_provision().networks(vec!["Maple-5G".into()]).bars(3).on_connect(move |_: &String| said.set("connect".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wifi_provision().networks(vec!["Maple-5G".into()]).bars(3).on_connect(move |_: &String| said.set("connect".into())))))
}

#[test]
fn wifi_provision_overrides_copy() {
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
