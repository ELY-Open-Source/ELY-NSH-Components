//! 2258 ControlPlan: generated from compose; renders and answers its checks.

use ely_nsh_industry::{control_plan};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(control_plan().part("Bracket B-12").rows(vec![vec!["Length".into(), "120 ± 0.2".into(), "Caliper".into(), "1/50".into(), "Quarantine".into()]]).phase(2).on_phase(move |i: &u32| said.set(format!("phase {i}").into())))))
}

#[test]
fn control_plan_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Quarantine").unwrap(), "missing {}; on screen: {:?}", "text:Quarantine", app.screen().texts());
    app.press("text:PROTOTYPE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:phase 0").unwrap(), "missing {}; on screen: {:?}", "text:said:phase 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CN_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4".into()), ("CN_EMPTY".into(), "QV1S0".into()), ("CN_PHASE".into(), "QV2S0".into()), ("CN_PHASES".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("CN_SORT".into(), "QV4S0 {column}".into()), ("CN_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(control_plan().part("Bracket B-12").rows(vec![vec!["Length".into(), "120 ± 0.2".into(), "Caliper".into(), "1/50".into(), "Quarantine".into()]]).phase(2).on_phase(move |i: &u32| said.set(format!("phase {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(control_plan().part("Bracket B-12").rows(vec![vec!["Length".into(), "120 ± 0.2".into(), "Caliper".into(), "1/50".into(), "Quarantine".into()]]).phase(2).on_phase(move |i: &u32| said.set(format!("phase {i}").into())))))
}

#[test]
fn control_plan_overrides_copy() {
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
