//! 1613 IntegrationBridge: generated from compose; renders and answers its checks.

use ely_nsh_home::{integration_bridge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(integration_bridge().pairs(vec!["HOST=hub.local".into()]).on_connect(move || said.set("connect".into())))))
}

#[test]
fn integration_bridge_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CONNECT BRIDGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:connect").unwrap(), "missing {}; on screen: {:?}", "text:said:connect", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IB_ADD".into(), "QV0S0".into()), ("IB_CHECKED".into(), "QV1S0 {item}".into()), ("IB_CONNECT".into(), "QV2S0".into()), ("IB_DUPLICATE".into(), "QV3S0".into()), ("IB_KEY".into(), "QV4S0".into()), ("IB_REMOVE".into(), "QV5S0 {name}".into()), ("IB_SERVICE".into(), "QV6S0".into()), ("IB_SERVICES".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into()), ("IB_SETTINGS".into(), "QV8S0".into()), ("IB_VALUE".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(integration_bridge().pairs(vec!["HOST=hub.local".into()]).on_connect(move || said.set("connect".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(integration_bridge().pairs(vec!["HOST=hub.local".into()]).on_connect(move || said.set("connect".into())))))
}

#[test]
fn integration_bridge_overrides_copy() {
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
