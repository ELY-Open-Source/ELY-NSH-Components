//! 1026 MasteryHeatmap: generated from compose; renders and answers its checks.

use ely_nsh_education::{mastery_heatmap};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(mastery_heatmap().students(vec!["Omar".into(), "Lina".into()]).skills(vec!["Ratios".into(), "Area".into()]).mastery(vec![vec![80.0, 40.0], vec![90.0, 50.0]])))
}

#[test]
fn mastery_heatmap_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:RECOMMENDED FOCUS").unwrap(), "missing {}; on screen: {:?}", "text:RECOMMENDED FOCUS", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MH_FOCUS".into(), "QV0S0".into()), ("MH_LABEL".into(), "QV1S0".into()), ("MH_LEGEND".into(), "QV2S0 | QV2S1".into()), ("MH_VIEW".into(), "QV3S0".into()), ("MH_VIEWS".into(), "QV4S0 | QV4S1".into()), ("MH_WEAKEST".into(), "QV5S0 {skill} {mean}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(mastery_heatmap().students(vec!["Omar".into(), "Lina".into()]).skills(vec!["Ratios".into(), "Area".into()]).mastery(vec![vec![80.0, 40.0], vec![90.0, 50.0]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(mastery_heatmap().students(vec!["Omar".into(), "Lina".into()]).skills(vec!["Ratios".into(), "Area".into()]).mastery(vec![vec![80.0, 40.0], vec![90.0, 50.0]])))
}

#[test]
fn mastery_heatmap_overrides_copy() {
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
