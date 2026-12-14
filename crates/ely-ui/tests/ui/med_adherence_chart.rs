//! 0909 MedAdherenceChart: generated from compose; renders and answers its checks.

use ely_nsh_medical::{med_adherence_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(med_adherence_chart().weeks(vec!["W1".into()]).taken(vec![vec![1.0, 1.0, 0.5, 1.0, 1.0, 1.0, 0.0]]).streak(3)))
}

#[test]
fn med_adherence_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:W1").unwrap(), "missing {}; on screen: {:?}", "text:W1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MH_DAYS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4 | QV0S5 | QV0S6".into()), ("MH_GRID".into(), "QV1S0".into()), ("MH_LEGEND".into(), "QV2S0 | QV2S1".into()), ("MH_PERCENT".into(), "QV3S0 {value}".into()), ("MH_SHARE".into(), "QV4S0".into()), ("MH_STREAK".into(), "QV5S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(med_adherence_chart().weeks(vec!["W1".into()]).taken(vec![vec![1.0, 1.0, 0.5, 1.0, 1.0, 1.0, 0.0]]).streak(3)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(med_adherence_chart().weeks(vec!["W1".into()]).taken(vec![vec![1.0, 1.0, 0.5, 1.0, 1.0, 1.0, 0.0]]).streak(3)))
}

#[test]
fn med_adherence_chart_overrides_copy() {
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
