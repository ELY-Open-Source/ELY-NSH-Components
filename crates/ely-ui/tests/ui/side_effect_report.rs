//! 0910 SideEffectReport: generated from compose; renders and answers its checks.

use ely_nsh_medical::{SideEffectReportEvent, side_effect_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(side_effect_report().medicines(vec!["Metformin".into()]).effects(vec!["Nausea".into(), "Rash".into()]).on_send(move |e: &SideEffectReportEvent| { let SideEffectReportEvent::Send(_, x, _, _, _, _) = e; said.set(format!("send {}", x.join(",")).into()) })))
}

#[test]
fn side_effect_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUBMIT REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Select at least one side effect.").unwrap(), "missing {}; on screen: {:?}", "text:Select at least one side effect.", app.screen().texts());
    app.press("text:RASH").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send Rash").unwrap(), "missing {}; on screen: {:?}", "text:said:send Rash", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SR_BEGAN".into(), "QV0S0".into()), ("SR_HOW_BAD".into(), "QV1S0".into()), ("SR_KEYS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("SR_MEDICINE".into(), "QV3S0".into()), ("SR_MONTHS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5 | QV4S6 | QV4S7 | QV4S8 | QV4S9 | QV4S10 | QV4S11".into()), ("SR_NO".into(), "QV5S0".into()), ("SR_NOTE".into(), "QV6S0".into()), ("SR_NOTE_HINT".into(), "QV7S0".into()), ("SR_PICK".into(), "QV8S0".into()), ("SR_SCALE".into(), "QV9S0 {n} {total}".into()), ("SR_SEND".into(), "QV10S0".into()), ("SR_STEP".into(), "QV11S0 {n} {total}".into()), ("SR_STILL".into(), "QV12S0".into()), ("SR_TITLE".into(), "QV13S0".into()), ("SR_WEEKDAYS".into(), "QV14S0 | QV14S1 | QV14S2 | QV14S3 | QV14S4 | QV14S5 | QV14S6".into()), ("SR_WHAT".into(), "QV15S0".into()), ("SR_YES".into(), "QV16S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(side_effect_report().medicines(vec!["Metformin".into()]).effects(vec!["Nausea".into(), "Rash".into()]).on_send(move |e: &SideEffectReportEvent| { let SideEffectReportEvent::Send(_, x, _, _, _, _) = e; said.set(format!("send {}", x.join(",")).into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(side_effect_report().medicines(vec!["Metformin".into()]).effects(vec!["Nausea".into(), "Rash".into()]).on_send(move |e: &SideEffectReportEvent| { let SideEffectReportEvent::Send(_, x, _, _, _, _) = e; said.set(format!("send {}", x.join(",")).into()) })))
}

#[test]
fn side_effect_report_overrides_copy() {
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
