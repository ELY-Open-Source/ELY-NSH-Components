//! 0419 FinancialStatements: generated from compose; renders and answers its checks.

use ely_nsh_finance::{financial_statements};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(financial_statements().periods(vec!["FY24".into()]).statements(vec![vec![vec!["REVENUE".into(), "391.0".into()]]]).on_basis(move |i: &u32| said.set(format!("basis {i}").into()))))
}

#[test]
fn financial_statements_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:391.0").unwrap(), "missing {}; on screen: {:?}", "text:391.0", app.screen().texts());
    app.press("text:QUARTERLY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:basis 1").unwrap(), "missing {}; on screen: {:?}", "text:said:basis 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FS_BASES".into(), "QV0S0 | QV0S1".into()), ("FS_BASIS".into(), "QV1S0".into()), ("FS_EMPTY".into(), "QV2S0".into()), ("FS_ITEM".into(), "QV3S0".into()), ("FS_PANELS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("FS_STATEMENTS".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("FS_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(financial_statements().periods(vec!["FY24".into()]).statements(vec![vec![vec!["REVENUE".into(), "391.0".into()]]]).on_basis(move |i: &u32| said.set(format!("basis {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(financial_statements().periods(vec!["FY24".into()]).statements(vec![vec![vec!["REVENUE".into(), "391.0".into()]]]).on_basis(move |i: &u32| said.set(format!("basis {i}").into()))))
}

#[test]
fn financial_statements_overrides_copy() {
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
