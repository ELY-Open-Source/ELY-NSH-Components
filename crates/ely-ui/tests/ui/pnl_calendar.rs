//! 0402 PnlCalendar: generated from compose; renders and answers its checks.

use ely_nsh_finance::{pnl_calendar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pnl_calendar().months(vec!["MAY".into(), "JUN".into()]).days(vec![vec![1.0; 5], vec![-1.0; 5]]).totals(vec!["+5".into(), "-5".into()]).on_month(move |m: &u32| said.set(format!("month {m}").into()))))
}

#[test]
fn pnl_calendar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:MAY").unwrap(), "missing {}; on screen: {:?}", "text:MAY", app.screen().texts());
    app.press("label:Next month").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:month 1").unwrap(), "missing {}; on screen: {:?}", "text:said:month 1", app.screen().texts());
    assert!(app.screen().matches("text:JUN").unwrap(), "missing {}; on screen: {:?}", "text:JUN", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PC_LEGEND".into(), "QV0S0 | QV0S1".into()), ("PC_NEXT".into(), "QV1S0".into()), ("PC_PREVIOUS".into(), "QV2S0".into()), ("PC_TITLE".into(), "QV3S0".into()), ("PC_TOTAL".into(), "QV4S0".into()), ("PC_WEEK".into(), "QV5S0 {n}".into()), ("PC_WEEKDAYS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pnl_calendar().months(vec!["MAY".into(), "JUN".into()]).days(vec![vec![1.0; 5], vec![-1.0; 5]]).totals(vec!["+5".into(), "-5".into()]).on_month(move |m: &u32| said.set(format!("month {m}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pnl_calendar().months(vec!["MAY".into(), "JUN".into()]).days(vec![vec![1.0; 5], vec![-1.0; 5]]).totals(vec!["+5".into(), "-5".into()]).on_month(move |m: &u32| said.set(format!("month {m}").into()))))
}

#[test]
fn pnl_calendar_overrides_copy() {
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
