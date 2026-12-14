//! 0866 ShiftHandoff: generated from compose; renders and answers its checks.

use ely_nsh_medical::{ShiftHandoffEvent, shift_handoff};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shift_handoff().patients(vec!["4A-01".into(), "4A-02".into()]).on_handoff(move |e: &ShiftHandoffEvent| { let ShiftHandoffEvent::Handoff(p, _) = e; said.set(format!("handoff {p}").into()) })))
}

#[test]
fn shift_handoff_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:4A-02").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:COMPLETE HANDOFF").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:handoff 1").unwrap(), "missing {}; on screen: {:?}", "text:said:handoff 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SH_HANDOFF".into(), "QV0S0".into()), ("SH_HINTS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("SH_PATIENT".into(), "QV2S0".into()), ("SH_SBAR".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("SH_TITLE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shift_handoff().patients(vec!["4A-01".into(), "4A-02".into()]).on_handoff(move |e: &ShiftHandoffEvent| { let ShiftHandoffEvent::Handoff(p, _) = e; said.set(format!("handoff {p}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shift_handoff().patients(vec!["4A-01".into(), "4A-02".into()]).on_handoff(move |e: &ShiftHandoffEvent| { let ShiftHandoffEvent::Handoff(p, _) = e; said.set(format!("handoff {p}").into()) })))
}

#[test]
fn shift_handoff_overrides_copy() {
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
