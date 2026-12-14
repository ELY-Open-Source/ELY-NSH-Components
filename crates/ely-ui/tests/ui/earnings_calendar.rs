//! 0420 EarningsCalendar: generated from compose; renders and answers its checks.

use ely_nsh_finance::{earnings_calendar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(earnings_calendar().reports(vec![vec!["2026-05-01".into(), "16:05".into(), "17:00".into(), "Apple".into(), "AMC".into()], vec!["2026-05-02".into(), "07:00".into(), "08:00".into(), "Nord".into(), "BMO".into()]]).watched(vec![1]).on_select(move |i: &u32| said.set(format!("report {i}").into()))))
}

#[test]
fn earnings_calendar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:APPLE").unwrap(), "missing {}; on screen: {:?}", "text:APPLE", app.screen().texts());
    app.press("text:WATCHLIST ONLY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:APPLE").unwrap(), "still shows {}; on screen: {:?}", "text:APPLE", app.screen().texts());
    app.press("text:NORD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:report 1").unwrap(), "missing {}; on screen: {:?}", "text:said:report 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EA_EMPTY".into(), "QV0S0".into()), ("EA_MINE".into(), "QV1S0".into()), ("EA_MONTHS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5 | QV2S6 | QV2S7 | QV2S8 | QV2S9 | QV2S10 | QV2S11".into()), ("EA_TITLE".into(), "QV3S0".into()), ("EA_TODAY".into(), "QV4S0".into()), ("EA_WEEKDAYS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 | QV5S5 | QV5S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(earnings_calendar().reports(vec![vec!["2026-05-01".into(), "16:05".into(), "17:00".into(), "Apple".into(), "AMC".into()], vec!["2026-05-02".into(), "07:00".into(), "08:00".into(), "Nord".into(), "BMO".into()]]).watched(vec![1]).on_select(move |i: &u32| said.set(format!("report {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(earnings_calendar().reports(vec![vec!["2026-05-01".into(), "16:05".into(), "17:00".into(), "Apple".into(), "AMC".into()], vec!["2026-05-02".into(), "07:00".into(), "08:00".into(), "Nord".into(), "BMO".into()]]).watched(vec![1]).on_select(move |i: &u32| said.set(format!("report {i}").into()))))
}

#[test]
fn earnings_calendar_overrides_copy() {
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
