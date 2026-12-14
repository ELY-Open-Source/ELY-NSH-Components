//! 0775 LaneRateTable: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{lane_rate_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lane_rate_table().rows(vec![vec!["OSLO".into(), "BERGEN".into(), "FTL".into(), "820".into(), "2027-06-30".into()]])))
}

#[test]
fn lane_rate_table_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:BERGEN").unwrap(), "missing {}; on screen: {:?}", "text:BERGEN", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LR_CLEAR".into(), "QV0S0".into()), ("LR_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4".into()), ("LR_LABEL".into(), "QV2S0".into()), ("LR_PLACEHOLDER".into(), "QV3S0".into()), ("LR_SEARCH".into(), "QV4S0".into()), ("LR_WORDS".into(), "QV5S0 | QV5S1 | QV5S2 {name} | QV5S3 | QV5S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lane_rate_table().rows(vec![vec!["OSLO".into(), "BERGEN".into(), "FTL".into(), "820".into(), "2027-06-30".into()]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lane_rate_table().rows(vec![vec!["OSLO".into(), "BERGEN".into(), "FTL".into(), "820".into(), "2027-06-30".into()]])))
}

#[test]
fn lane_rate_table_overrides_copy() {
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
