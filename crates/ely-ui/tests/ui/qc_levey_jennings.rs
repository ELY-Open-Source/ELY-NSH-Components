//! 0892 QcLeveyJennings: generated from compose; renders and answers its checks.

use ely_nsh_medical::{qc_levey_jennings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(qc_levey_jennings().runs(vec!["1".into(), "2".into()]).values(vec![5.0, 6.2]).mean(5.0).sd(0.3).unit("mmol/L")))
}

#[test]
fn qc_levey_jennings_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Westgard rule Violation").unwrap(), "missing {}; on screen: {:?}", "label:Westgard rule Violation", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("QC_BROKEN".into(), "QV0S0".into()), ("QC_CHART".into(), "QV1S0".into()), ("QC_OK".into(), "QV2S0".into()), ("QC_RULE".into(), "QV3S0".into()), ("QC_SERIES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5".into()), ("QC_STATS".into(), "QV5S0".into()), ("QC_STAT_NAMES".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("QC_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(qc_levey_jennings().runs(vec!["1".into(), "2".into()]).values(vec![5.0, 6.2]).mean(5.0).sd(0.3).unit("mmol/L")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(qc_levey_jennings().runs(vec!["1".into(), "2".into()]).values(vec![5.0, 6.2]).mean(5.0).sd(0.3).unit("mmol/L")))
}

#[test]
fn qc_levey_jennings_overrides_copy() {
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
