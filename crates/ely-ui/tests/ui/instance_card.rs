//! 1237 InstanceCard: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{instance_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(instance_card().name("web-1").machine("e2-small").region("eu-west").cpu(vec![20.0, 42.0]).usage(vec![61.0, 30.0]).on_connect(move || said.set("connect".into())))))
}

#[test]
fn instance_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:42%").unwrap(), "missing {}; on screen: {:?}", "text:42%", app.screen().texts());
    app.press("text:SSH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:connect").unwrap(), "missing {}; on screen: {:?}", "text:said:connect", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IN_ACTIONS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("IN_CONNECT".into(), "QV1S0".into()), ("IN_MORE".into(), "QV2S0".into()), ("IN_STATES".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("IN_TRACE".into(), "QV4S0".into()), ("IN_USE".into(), "QV5S0".into()), ("IN_USE_NAMES".into(), "QV6S0 | QV6S1 | QV6S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(instance_card().name("web-1").machine("e2-small").region("eu-west").cpu(vec![20.0, 42.0]).usage(vec![61.0, 30.0]).on_connect(move || said.set("connect".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(instance_card().name("web-1").machine("e2-small").region("eu-west").cpu(vec![20.0, 42.0]).usage(vec![61.0, 30.0]).on_connect(move || said.set("connect".into())))))
}

#[test]
fn instance_card_overrides_copy() {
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
