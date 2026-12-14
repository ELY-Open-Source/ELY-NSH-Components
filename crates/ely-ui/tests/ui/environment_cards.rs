//! 1188 EnvironmentCards: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{environment_cards};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(environment_cards().names(vec!["Staging".into(), "Prod".into()]).versions(vec!["v1".into(), "v2".into()]).times(vec!["1d".into(), "2h".into()]).health(vec![0, 1]).latency(vec![vec![80.0, 90.0], vec![120.0, 140.0]]).on_deploy(move |i: &u32| said.set(format!("deploy {i}").into())))))
}

#[test]
fn environment_cards_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DEPLOY >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:deploy 1").unwrap(), "missing {}; on screen: {:?}", "text:said:deploy 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EC_DEPLOY".into(), "QV0S0".into()), ("EC_HEALTH".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("EC_LATENCY".into(), "QV2S0".into()), ("EC_TITLE".into(), "QV3S0".into()), ("EC_UNIT".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(environment_cards().names(vec!["Staging".into(), "Prod".into()]).versions(vec!["v1".into(), "v2".into()]).times(vec!["1d".into(), "2h".into()]).health(vec![0, 1]).latency(vec![vec![80.0, 90.0], vec![120.0, 140.0]]).on_deploy(move |i: &u32| said.set(format!("deploy {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(environment_cards().names(vec!["Staging".into(), "Prod".into()]).versions(vec!["v1".into(), "v2".into()]).times(vec!["1d".into(), "2h".into()]).health(vec![0, 1]).latency(vec![vec![80.0, 90.0], vec![120.0, 140.0]]).on_deploy(move |i: &u32| said.set(format!("deploy {i}").into())))))
}

#[test]
fn environment_cards_overrides_copy() {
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
