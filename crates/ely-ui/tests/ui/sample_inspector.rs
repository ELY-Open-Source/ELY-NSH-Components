//! 2592 SampleInspector: generated from compose; renders and answers its checks.

use ely_nsh_ai::{sample_inspector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sample_inspector().inputs(vec!["2+2".into()]).expected(vec!["4".into()]).outputs(vec!["5".into()]).on_flag(move |i: &u32| said.set(format!("flag {i}").into())))))
}

#[test]
fn sample_inspector_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:FAIL").unwrap(), "missing {}; on screen: {:?}", "text:FAIL", app.screen().texts());
    app.press("text:FLAG SAMPLE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:flag 0").unwrap(), "missing {}; on screen: {:?}", "text:said:flag 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SI_ELLIPSIS".into(), "QV0S0".into()), ("SI_FAIL".into(), "QV1S0".into()), ("SI_FLAG".into(), "QV2S0".into()), ("SI_NEXT".into(), "QV3S0".into()), ("SI_PAGE".into(), "QV4S0 {n}".into()), ("SI_PAGES".into(), "QV5S0".into()), ("SI_PASS".into(), "QV6S0".into()), ("SI_PREVIOUS".into(), "QV7S0".into()), ("SI_TERMS".into(), "QV8S0 | QV8S1 | QV8S2".into()), ("SI_TITLE".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sample_inspector().inputs(vec!["2+2".into()]).expected(vec!["4".into()]).outputs(vec!["5".into()]).on_flag(move |i: &u32| said.set(format!("flag {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sample_inspector().inputs(vec!["2+2".into()]).expected(vec!["4".into()]).outputs(vec!["5".into()]).on_flag(move |i: &u32| said.set(format!("flag {i}").into())))))
}

#[test]
fn sample_inspector_overrides_copy() {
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
