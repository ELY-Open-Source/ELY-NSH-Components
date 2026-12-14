//! 0884 ImagingReportEditor: generated from compose; renders and answers its checks.

use ely_nsh_medical::{imaging_report_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(imaging_report_editor().templates(vec!["Chest".into()]).bodies(vec!["FINDINGS:".into()]).phrases(vec!["No pneumothorax.".into()]).on_finalise(move |t: &String| { said.set(format!("final {}", t.len()).into()) })))
}

#[test]
fn imaging_report_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NO PNEUMOTHORAX.").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:FINALISE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:final 26").unwrap(), "missing {}; on screen: {:?}", "text:said:final 26", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IE_FINALISE".into(), "QV0S0".into()), ("IE_PHRASES".into(), "QV1S0".into()), ("IE_REPORT".into(), "QV2S0".into()), ("IE_TEMPLATE".into(), "QV3S0".into()), ("IE_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(imaging_report_editor().templates(vec!["Chest".into()]).bodies(vec!["FINDINGS:".into()]).phrases(vec!["No pneumothorax.".into()]).on_finalise(move |t: &String| { said.set(format!("final {}", t.len()).into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(imaging_report_editor().templates(vec!["Chest".into()]).bodies(vec!["FINDINGS:".into()]).phrases(vec!["No pneumothorax.".into()]).on_finalise(move |t: &String| { said.set(format!("final {}", t.len()).into()) })))
}

#[test]
fn imaging_report_editor_overrides_copy() {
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
