//! 0911 InsuranceCoverageCheck: generated from compose; renders and answers its checks.

use ely_nsh_medical::{insurance_coverage_check};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(insurance_coverage_check().drugs(vec!["Ozempic".into()]).tiers(vec!["3".into()]).copays(vec!["520 NOK".into()]).limits(vec!["4/28d".into()]).prior(vec![0])))
}

#[test]
fn insurance_coverage_check_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OZEMPIC").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:520 NOK").unwrap(), "missing {}; on screen: {:?}", "text:520 NOK", app.screen().texts());
    assert!(app.screen().matches("text:Prescriber approval is required before reimbursement.").unwrap(), "missing {}; on screen: {:?}", "text:Prescriber approval is required before reimbursement.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IV_CLEAR".into(), "QV0S0".into()), ("IV_COVERAGE".into(), "QV1S0".into()), ("IV_FIELDS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("IV_NONE".into(), "QV3S0".into()), ("IV_PLACEHOLDER".into(), "QV4S0".into()), ("IV_PRIOR".into(), "QV5S0".into()), ("IV_PRIOR_BODY".into(), "QV6S0".into()), ("IV_RESULTS".into(), "QV7S0".into()), ("IV_SEARCH".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(insurance_coverage_check().drugs(vec!["Ozempic".into()]).tiers(vec!["3".into()]).copays(vec!["520 NOK".into()]).limits(vec!["4/28d".into()]).prior(vec![0])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(insurance_coverage_check().drugs(vec!["Ozempic".into()]).tiers(vec!["3".into()]).copays(vec!["520 NOK".into()]).limits(vec!["4/28d".into()]).prior(vec![0])))
}

#[test]
fn insurance_coverage_check_overrides_copy() {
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
