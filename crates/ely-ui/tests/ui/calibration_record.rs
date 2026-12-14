//! 2217 CalibrationRecord: generated from compose; renders and answers its checks.

use ely_nsh_industry::{calibration_record};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(calibration_record().instrument("PT-114").terms(vec!["Range".into()]).details(vec!["0-10 bar".into()]).rows(vec![vec!["5.00".into(), "5.06".into(), "5.01".into(), "0.1%".into()]]).verified(true))))
}

#[test]
fn calibration_record_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:0-10 bar").unwrap(), "missing {}; on screen: {:?}", "text:0-10 bar", app.screen().texts());
    assert!(app.screen().matches("text:PASS").unwrap(), "missing {}; on screen: {:?}", "text:PASS", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CR_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("CR_DETAILS".into(), "QV1S0".into()), ("CR_EMPTY".into(), "QV2S0".into()), ("CR_FAIL".into(), "QV3S0".into()), ("CR_PASS".into(), "QV4S0".into()), ("CR_POINTS".into(), "QV5S0".into()), ("CR_SORT".into(), "QV6S0 {column}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(calibration_record().instrument("PT-114").terms(vec!["Range".into()]).details(vec!["0-10 bar".into()]).rows(vec![vec!["5.00".into(), "5.06".into(), "5.01".into(), "0.1%".into()]]).verified(true))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(calibration_record().instrument("PT-114").terms(vec!["Range".into()]).details(vec!["0-10 bar".into()]).rows(vec![vec!["5.00".into(), "5.06".into(), "5.01".into(), "0.1%".into()]]).verified(true))))
}

#[test]
fn calibration_record_overrides_copy() {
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
