//! 0750 AbcAnalysisChart: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{abc_analysis_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(abc_analysis_chart().value(vec![80.0, 15.0, 5.0]).counts(vec![20.0, 30.0, 50.0]).cuts(vec!["80%".into(), "95%".into(), "100%".into()]).currency("EUR")))
}

#[test]
fn abc_analysis_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:95%").unwrap(), "missing {}; on screen: {:?}", "text:95%", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AB_CLASSES".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("AB_COUNT".into(), "QV1S0".into()), ("AB_CUTS".into(), "QV2S0".into()), ("AB_SERIES".into(), "QV3S0".into()), ("AB_TOTAL".into(), "QV4S0".into()), ("AB_UNIT".into(), "QV5S0".into()), ("AB_VALUE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(abc_analysis_chart().value(vec![80.0, 15.0, 5.0]).counts(vec![20.0, 30.0, 50.0]).cuts(vec!["80%".into(), "95%".into(), "100%".into()]).currency("EUR")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(abc_analysis_chart().value(vec![80.0, 15.0, 5.0]).counts(vec![20.0, 30.0, 50.0]).cuts(vec!["80%".into(), "95%".into(), "100%".into()]).currency("EUR")))
}

#[test]
fn abc_analysis_chart_overrides_copy() {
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
