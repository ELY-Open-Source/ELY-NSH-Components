//! 0889 VisualAcuityChart: generated from compose; renders and answers its checks.

use ely_nsh_medical::{VisualAcuityChartEvent, visual_acuity_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(visual_acuity_chart().lines(vec!["E".into(), "F P".into(), "T O Z".into()]).scores(vec!["20/200".into(), "20/100".into(), "20/70".into()]).on_result(move |e: &VisualAcuityChartEvent| { let VisualAcuityChartEvent::Result(_, s) = e; said.set(format!("acuity {s}").into()) })))
}

#[test]
fn visual_acuity_chart_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:READ").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:READ").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:acuity 20/100").unwrap(), "missing {}; on screen: {:?}", "text:said:acuity 20/100", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VA_ACUITY".into(), "QV0S0".into()), ("VA_CHART".into(), "QV1S0".into()), ("VA_EYE".into(), "QV2S0".into()), ("VA_EYES".into(), "QV3S0 | QV3S1".into()), ("VA_LIGHT".into(), "QV4S0".into()), ("VA_MARK".into(), "QV5S0".into()), ("VA_MARKS".into(), "QV6S0 | QV6S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(visual_acuity_chart().lines(vec!["E".into(), "F P".into(), "T O Z".into()]).scores(vec!["20/200".into(), "20/100".into(), "20/70".into()]).on_result(move |e: &VisualAcuityChartEvent| { let VisualAcuityChartEvent::Result(_, s) = e; said.set(format!("acuity {s}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(visual_acuity_chart().lines(vec!["E".into(), "F P".into(), "T O Z".into()]).scores(vec!["20/200".into(), "20/100".into(), "20/70".into()]).on_result(move |e: &VisualAcuityChartEvent| { let VisualAcuityChartEvent::Result(_, s) = e; said.set(format!("acuity {s}").into()) })))
}

#[test]
fn visual_acuity_chart_overrides_copy() {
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
