//! 2230 WorkInstruction: generated from compose; renders and answers its checks.

use ely_nsh_industry::{work_instruction};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(work_instruction().steps(vec!["Seat bracket".into(), "Torque bolts".into()]).details(vec!["".into(), "".into()]).on_step(move |i: &u32| said.set(format!("step {i}").into())))))
}

#[test]
fn work_instruction_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CONFIRM STEP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:step 1").unwrap(), "missing {}; on screen: {:?}", "text:said:step 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WI_CONFIRM".into(), "QV0S0".into()), ("WI_DONE".into(), "QV1S0 {step}".into()), ("WI_NO_PICTURE".into(), "QV2S0".into()), ("WI_STEP".into(), "QV3S0 {n} {total} {step}".into()), ("WI_TITLE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(work_instruction().steps(vec!["Seat bracket".into(), "Torque bolts".into()]).details(vec!["".into(), "".into()]).on_step(move |i: &u32| said.set(format!("step {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(work_instruction().steps(vec!["Seat bracket".into(), "Torque bolts".into()]).details(vec!["".into(), "".into()]).on_step(move |i: &u32| said.set(format!("step {i}").into())))))
}

#[test]
fn work_instruction_overrides_copy() {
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
