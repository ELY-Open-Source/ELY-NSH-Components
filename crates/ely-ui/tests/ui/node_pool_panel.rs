//! 1240 NodePoolPanel: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{node_pool_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(node_pool_panel().pools(vec!["default".into(), "gpu".into()]).machines(vec!["e2".into(), "a2".into()]).counts(vec![3, 2]).limit(10).on_save(move |e: &ely_nsh_devtools::NodePoolPanelEvent| { let ely_nsh_devtools::NodePoolPanelEvent::Save(p, n, a, lo, hi) = e; said.set(format!("save {p} {n} {a} {lo} {hi}").into()) }))))
}

#[test]
fn node_pool_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:GPU").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:APPLY POOL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 1 2 false 1 5").unwrap(), "missing {}; on screen: {:?}", "text:said:save 1 2 false 1 5", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("NP_AUTO".into(), "QV0S0".into()), ("NP_AUTO_HINT".into(), "QV1S0".into()), ("NP_BOUNDS".into(), "QV2S0".into()), ("NP_COUNT".into(), "QV3S0 {n}".into()), ("NP_FORMAT".into(), "QV4S0 {value}".into()), ("NP_LINE".into(), "QV5S0 {type} {n}".into()), ("NP_NODES".into(), "QV6S0".into()), ("NP_NODES_HINT".into(), "QV7S0".into()), ("NP_NONE".into(), "QV8S0".into()), ("NP_OFF".into(), "QV9S0".into()), ("NP_ON".into(), "QV10S0".into()), ("NP_POOLS".into(), "QV11S0".into()), ("NP_SAVE".into(), "QV12S0".into()), ("NP_THUMBS".into(), "QV13S0 | QV13S1".into()), ("NP_TITLE".into(), "QV14S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(node_pool_panel().pools(vec!["default".into(), "gpu".into()]).machines(vec!["e2".into(), "a2".into()]).counts(vec![3, 2]).limit(10).on_save(move |e: &ely_nsh_devtools::NodePoolPanelEvent| { let ely_nsh_devtools::NodePoolPanelEvent::Save(p, n, a, lo, hi) = e; said.set(format!("save {p} {n} {a} {lo} {hi}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(node_pool_panel().pools(vec!["default".into(), "gpu".into()]).machines(vec!["e2".into(), "a2".into()]).counts(vec![3, 2]).limit(10).on_save(move |e: &ely_nsh_devtools::NodePoolPanelEvent| { let ely_nsh_devtools::NodePoolPanelEvent::Save(p, n, a, lo, hi) = e; said.set(format!("save {p} {n} {a} {lo} {hi}").into()) }))))
}

#[test]
fn node_pool_panel_overrides_copy() {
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
