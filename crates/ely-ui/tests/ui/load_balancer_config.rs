//! 1245 LoadBalancerConfig: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{load_balancer_config};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(load_balancer_config().targets(vec!["10.0.0.4:80".into(), "10.0.0.5:80".into()]).path("/health").interval(10.0).on_save(move |e: &ely_nsh_devtools::LoadBalancerConfigEvent| { let ely_nsh_devtools::LoadBalancerConfigEvent::Save(m, t, p, i) = e; said.set(format!("save {m} {} {p} {i}", t.len()).into()) }))))
}

#[test]
fn load_balancer_config_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LEAST CONN").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE CONFIG").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 1 2 /health 10").unwrap(), "missing {}; on screen: {:?}", "text:said:save 1 2 /health 10", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LB_ACTIONS".into(), "QV0S0 {name} | QV0S1 {name} | QV0S2 {name}".into()), ("LB_ADD".into(), "QV1S0".into()), ("LB_INTERVAL".into(), "QV2S0".into()), ("LB_INTERVAL_HINT".into(), "QV3S0".into()), ("LB_LIMIT".into(), "QV4S0".into()), ("LB_METHOD".into(), "QV5S0".into()), ("LB_METHODS".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("LB_METHOD_HINTS".into(), "QV7S0 | QV7S1 | QV7S2".into()), ("LB_PATH".into(), "QV8S0".into()), ("LB_PATH_HINT".into(), "QV9S0".into()), ("LB_SAVE".into(), "QV10S0".into()), ("LB_TARGET".into(), "QV11S0 {n}".into()), ("LB_TARGETS".into(), "QV12S0".into()), ("LB_TITLE".into(), "QV13S0".into()), ("LB_UNITS".into(), "QV14S0 | QV14S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(load_balancer_config().targets(vec!["10.0.0.4:80".into(), "10.0.0.5:80".into()]).path("/health").interval(10.0).on_save(move |e: &ely_nsh_devtools::LoadBalancerConfigEvent| { let ely_nsh_devtools::LoadBalancerConfigEvent::Save(m, t, p, i) = e; said.set(format!("save {m} {} {p} {i}", t.len()).into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(load_balancer_config().targets(vec!["10.0.0.4:80".into(), "10.0.0.5:80".into()]).path("/health").interval(10.0).on_save(move |e: &ely_nsh_devtools::LoadBalancerConfigEvent| { let ely_nsh_devtools::LoadBalancerConfigEvent::Save(m, t, p, i) = e; said.set(format!("save {m} {} {p} {i}", t.len()).into()) }))))
}

#[test]
fn load_balancer_config_overrides_copy() {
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
