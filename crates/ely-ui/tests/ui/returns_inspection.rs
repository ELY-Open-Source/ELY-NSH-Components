//! 0737 ReturnsInspection: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{ReturnsInspectionEvent, returns_inspection};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(returns_inspection().item("LAMP-OAK").on_record(move |e: &ReturnsInspectionEvent| { let ReturnsInspectionEvent::Record(c, f, _) = e; said.set(format!("record {c} {f}").into()) })))
}

#[test]
fn returns_inspection_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SCRAP").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:LOG INSPECTION").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:record 0 2").unwrap(), "missing {}; on screen: {:?}", "text:said:record 0 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RI_CONDITION".into(), "QV0S0".into()), ("RI_CONDITIONS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("RI_FATE".into(), "QV2S0".into()), ("RI_FATES".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("RI_NOTE".into(), "QV4S0".into()), ("RI_NOTE_HINT".into(), "QV5S0".into()), ("RI_NO_PHOTO".into(), "QV6S0".into()), ("RI_RECORD".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(returns_inspection().item("LAMP-OAK").on_record(move |e: &ReturnsInspectionEvent| { let ReturnsInspectionEvent::Record(c, f, _) = e; said.set(format!("record {c} {f}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(returns_inspection().item("LAMP-OAK").on_record(move |e: &ReturnsInspectionEvent| { let ReturnsInspectionEvent::Record(c, f, _) = e; said.set(format!("record {c} {f}").into()) })))
}

#[test]
fn returns_inspection_overrides_copy() {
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
