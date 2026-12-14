//! 0427 FilingsList: generated from compose; renders and answers its checks.

use ely_nsh_finance::{filings_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(filings_list().filings(vec!["10-K ANNUAL REPORT".into()]).sizes(vec![2.0e6]).dates(vec!["2025-11-01".into()])))
}

#[test]
fn filings_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:10-K ANNUAL REPORT").unwrap(), "missing {}; on screen: {:?}", "text:10-K ANNUAL REPORT", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FL_FORMS".into(), "QV0S0".into()), ("FL_FORM_TYPES".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("FL_LABELS".into(), "QV2S0 {name} | QV2S1 {name} | QV2S2 | QV2S3 | QV2S4 {n} | QV2S5 | QV2S6 | QV2S7 | QV2S8".into()), ("FL_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(filings_list().filings(vec!["10-K ANNUAL REPORT".into()]).sizes(vec![2.0e6]).dates(vec!["2025-11-01".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(filings_list().filings(vec!["10-K ANNUAL REPORT".into()]).sizes(vec![2.0e6]).dates(vec!["2025-11-01".into()])))
}

#[test]
fn filings_list_overrides_copy() {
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
