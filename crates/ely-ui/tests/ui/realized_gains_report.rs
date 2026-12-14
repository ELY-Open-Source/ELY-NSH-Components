//! 0412 RealizedGainsReport: generated from compose; renders and answers its checks.

use ely_nsh_finance::{realized_gains_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(realized_gains_report().years(vec!["2025".into()]).totals(vec!["1,200".into(), "3,400".into(), "4,600".into()]).on_export(move || said.set("export".into()))))
}

#[test]
fn realized_gains_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:4,600").unwrap(), "missing {}; on screen: {:?}", "text:4,600", app.screen().texts());
    app.press("text:EXPORT CSV").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:export").unwrap(), "missing {}; on screen: {:?}", "text:said:export", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RG_EXPORT".into(), "QV0S0".into()), ("RG_MONTHS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4 | QV1S5 | QV1S6 | QV1S7 | QV1S8 | QV1S9 | QV1S10 | QV1S11".into()), ("RG_SERIES".into(), "QV2S0 | QV2S1".into()), ("RG_TITLE".into(), "QV3S0".into()), ("RG_TOTALS".into(), "QV4S0".into()), ("RG_TOTAL_NAMES".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("RG_UNIT".into(), "QV6S0".into()), ("RG_YEAR".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(realized_gains_report().years(vec!["2025".into()]).totals(vec!["1,200".into(), "3,400".into(), "4,600".into()]).on_export(move || said.set("export".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(realized_gains_report().years(vec!["2025".into()]).totals(vec!["1,200".into(), "3,400".into(), "4,600".into()]).on_export(move || said.set("export".into()))))
}

#[test]
fn realized_gains_report_overrides_copy() {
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
