//! 2246 SamplingPlan: generated from compose; renders and answers its checks.

use ely_nsh_industry::{sampling_plan};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sampling_plan().lot(1200).sample(80).accept(2).reject(3).level(1).on_level(move |i: &u32| said.set(format!("level {i}").into())))))
}

#[test]
fn sampling_plan_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/1200/").unwrap(), "missing {}; on screen: {:?}", "text:/1200/", app.screen().texts());
    app.press("text:III").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:level 2").unwrap(), "missing {}; on screen: {:?}", "text:said:level 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SA_AQL".into(), "QV0S0".into()), ("SA_AQLS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("SA_CHECKED".into(), "QV2S0 {item}".into()), ("SA_LEVEL".into(), "QV3S0".into()), ("SA_LEVELS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("SA_LOT".into(), "QV5S0 {n}".into()), ("SA_PLAN".into(), "QV6S0".into()), ("SA_TERMS".into(), "QV7S0 | QV7S1 | QV7S2".into()), ("SA_TITLE".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sampling_plan().lot(1200).sample(80).accept(2).reject(3).level(1).on_level(move |i: &u32| said.set(format!("level {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sampling_plan().lot(1200).sample(80).accept(2).reject(3).level(1).on_level(move |i: &u32| said.set(format!("level {i}").into())))))
}

#[test]
fn sampling_plan_overrides_copy() {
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
