//! 0848 RescheduleDialog: generated from compose; renders and answers its checks.

use ely_nsh_medical::{reschedule_dialog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(reschedule_dialog().open(true).current("TUE 14:30").date("2026-12-09").on_move(move |a: &String| said.set(format!("move {a}").into()))))
}

#[test]
fn reschedule_dialog_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MOVE VISIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:move 2026-12-09T09:00").unwrap(), "missing {}; on screen: {:?}", "text:said:move 2026-12-09T09:00", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RD_ACTIONS".into(), "QV0S0".into()), ("RD_BUTTONS".into(), "QV1S0 | QV1S1".into()), ("RD_CURRENT".into(), "QV2S0".into()), ("RD_DATE".into(), "QV3S0".into()), ("RD_KEYS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("RD_MONTHS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 | QV5S5 | QV5S6 | QV5S7 | QV5S8 | QV5S9 | QV5S10 | QV5S11".into()), ("RD_TIME".into(), "QV6S0".into()), ("RD_TITLE".into(), "QV7S0".into()), ("RD_WEEKDAYS".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3 | QV8S4 | QV8S5 | QV8S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(reschedule_dialog().open(true).current("TUE 14:30").date("2026-12-09").on_move(move |a: &String| said.set(format!("move {a}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(reschedule_dialog().open(true).current("TUE 14:30").date("2026-12-09").on_move(move |a: &String| said.set(format!("move {a}").into()))))
}

#[test]
fn reschedule_dialog_overrides_copy() {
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
