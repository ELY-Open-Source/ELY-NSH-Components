//! 0794 VehicleInspection: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{VehicleInspectionEvent, vehicle_inspection};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(vehicle_inspection().parts(vec!["TYRES".into(), "LIGHTS".into()]).on_submit(move |e: &VehicleInspectionEvent| { let VehicleInspectionEvent::Submit(d, _) = e; said.set(format!("submit {}", d.len()).into()) })))
}

#[test]
fn vehicle_inspection_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DEFECT >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Report safety-critical defects to fleet maintenance before leaving depot.").unwrap(), "missing {}; on screen: {:?}", "text:Report safety-critical defects to fleet maintenance before leaving depot.", app.screen().texts());
    app.press("text:SUBMIT INSPECTION").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:submit 1").unwrap(), "missing {}; on screen: {:?}", "text:said:submit 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VI_FOUND".into(), "QV0S0 {n}".into()), ("VI_FOUND_BODY".into(), "QV1S0".into()), ("VI_MARKS".into(), "QV2S0 | QV2S1".into()), ("VI_NOTE".into(), "QV3S0".into()), ("VI_NOTE_HINT".into(), "QV4S0".into()), ("VI_SUBMIT".into(), "QV5S0".into()), ("VI_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(vehicle_inspection().parts(vec!["TYRES".into(), "LIGHTS".into()]).on_submit(move |e: &VehicleInspectionEvent| { let VehicleInspectionEvent::Submit(d, _) = e; said.set(format!("submit {}", d.len()).into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(vehicle_inspection().parts(vec!["TYRES".into(), "LIGHTS".into()]).on_submit(move |e: &VehicleInspectionEvent| { let VehicleInspectionEvent::Submit(d, _) = e; said.set(format!("submit {}", d.len()).into()) })))
}

#[test]
fn vehicle_inspection_overrides_copy() {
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
