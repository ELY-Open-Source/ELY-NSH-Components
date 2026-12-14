//! 2568 ConnectorCard: generated from compose; renders and answers its checks.

use ely_nsh_ai::{connector_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(connector_card().name("Drive").about("Files and folders").connected(false).scopes(vec!["Read".into()]).on_connect(move |c: &bool| said.set(format!("connect {c}").into())))))
}

#[test]
fn connector_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CONNECT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:connect true").unwrap(), "missing {}; on screen: {:?}", "text:said:connect true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CN_CONNECT".into(), "QV0S0".into()), ("CN_CONNECTED".into(), "QV1S0".into()), ("CN_DISCONNECT".into(), "QV2S0".into()), ("CN_OFF".into(), "QV3S0".into()), ("CN_SCOPES".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(connector_card().name("Drive").about("Files and folders").connected(false).scopes(vec!["Read".into()]).on_connect(move |c: &bool| said.set(format!("connect {c}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(connector_card().name("Drive").about("Files and folders").connected(false).scopes(vec!["Read".into()]).on_connect(move |c: &bool| said.set(format!("connect {c}").into())))))
}

#[test]
fn connector_card_overrides_copy() {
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
