//! 0822 LabResultCard: generated from compose; renders and answers its checks.

use ely_nsh_medical::{lab_result_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lab_result_card().test("LDL").value(4.2).unit("mmol/L").low(0.0).high(3.0).trend(vec![3.1, 3.6])))
}

#[test]
fn lab_result_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:HIGH").unwrap(), "missing {}; on screen: {:?}", "text:HIGH", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LR_FLAGS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("LR_RANGE".into(), "QV1S0 {low} {high}".into()), ("LR_RESULT".into(), "QV2S0".into()), ("LR_TREND".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lab_result_card().test("LDL").value(4.2).unit("mmol/L").low(0.0).high(3.0).trend(vec![3.1, 3.6])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lab_result_card().test("LDL").value(4.2).unit("mmol/L").low(0.0).high(3.0).trend(vec![3.1, 3.6])))
}

#[test]
fn lab_result_card_overrides_copy() {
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
