//! 2185 ProcessMimic: generated from compose; renders and answers its checks.

use ely_nsh_industry::{process_mimic};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(process_mimic().units(vec!["Feed".into(), "Reactor".into()]).flows(vec![vec![0.0, 12.0], vec![0.0, 0.0]]).states(vec!["Run".into(), "Idle".into()]).on_inspect(move |i: &u32| said.set(format!("unit {i}").into())))))
}

#[test]
fn process_mimic_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Process flow/").unwrap(), "missing {}; on screen: {:?}", "label:/Process flow/", app.screen().texts());
    app.press("label:/^Reactor Idle$/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:unit 1").unwrap(), "missing {}; on screen: {:?}", "text:said:unit 1", app.screen().texts());
    app.press("label:/^Reactor$/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^12/").unwrap(), "missing {}; on screen: {:?}", "text:/^12/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PM_STATUS".into(), "QV0S0".into()), ("PM_TITLE".into(), "QV1S0".into()), ("PM_UNIT".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(process_mimic().units(vec!["Feed".into(), "Reactor".into()]).flows(vec![vec![0.0, 12.0], vec![0.0, 0.0]]).states(vec!["Run".into(), "Idle".into()]).on_inspect(move |i: &u32| said.set(format!("unit {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(process_mimic().units(vec!["Feed".into(), "Reactor".into()]).flows(vec![vec![0.0, 12.0], vec![0.0, 0.0]]).states(vec!["Run".into(), "Idle".into()]).on_inspect(move |i: &u32| said.set(format!("unit {i}").into())))))
}

#[test]
fn process_mimic_overrides_copy() {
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
