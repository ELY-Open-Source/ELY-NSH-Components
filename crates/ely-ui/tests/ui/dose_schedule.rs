//! 0895 DoseSchedule: generated from compose; renders and answers its checks.

use ely_nsh_medical::{dose_schedule};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dose_schedule().medicines(vec!["Metformin".into()]).doses(vec![vec![1.0, 0.0, 1.0, 0.0]])))
}

#[test]
fn dose_schedule_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:METFORMIN").unwrap(), "missing {}; on screen: {:?}", "text:METFORMIN", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DD_GRID".into(), "QV0S0".into()), ("DD_LEGEND".into(), "QV1S0 | QV1S1".into()), ("DD_TIMES".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("DD_TITLE".into(), "QV3S0".into()), ("DD_TOTAL".into(), "QV4S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dose_schedule().medicines(vec!["Metformin".into()]).doses(vec![vec![1.0, 0.0, 1.0, 0.0]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dose_schedule().medicines(vec!["Metformin".into()]).doses(vec![vec![1.0, 0.0, 1.0, 0.0]])))
}

#[test]
fn dose_schedule_overrides_copy() {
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
