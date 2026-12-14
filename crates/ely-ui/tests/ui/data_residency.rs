//! 2633 DataResidency: generated from compose; renders and answers its checks.

use ely_nsh_ai::{data_residency};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(data_residency().regions(vec!["EU".into(), "US".into()]).latencies(vec!["40 ms".into(), "90 ms".into()]).facts(vec!["Frankfurt".into(), "Frankfurt".into(), "Dublin".into()]).on_change(move |i: &u32| said.set(format!("region {i}").into())))))
}

#[test]
fn data_residency_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Dublin").unwrap(), "missing {}; on screen: {:?}", "text:Dublin", app.screen().texts());
    app.press("text:US").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:region 1").unwrap(), "missing {}; on screen: {:?}", "text:said:region 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DR_NOTE".into(), "QV0S0".into()), ("DR_NOTE_BODY".into(), "QV1S0".into()), ("DR_REGION".into(), "QV2S0".into()), ("DR_TERMS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("DR_WHERE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(data_residency().regions(vec!["EU".into(), "US".into()]).latencies(vec!["40 ms".into(), "90 ms".into()]).facts(vec!["Frankfurt".into(), "Frankfurt".into(), "Dublin".into()]).on_change(move |i: &u32| said.set(format!("region {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(data_residency().regions(vec!["EU".into(), "US".into()]).latencies(vec!["40 ms".into(), "90 ms".into()]).facts(vec!["Frankfurt".into(), "Frankfurt".into(), "Dublin".into()]).on_change(move |i: &u32| said.set(format!("region {i}").into())))))
}

#[test]
fn data_residency_overrides_copy() {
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
