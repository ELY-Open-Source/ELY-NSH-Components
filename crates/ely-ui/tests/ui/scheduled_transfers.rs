//! 0499 ScheduledTransfers: generated from compose; renders and answers its checks.

use ely_nsh_banking::{scheduled_transfers};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scheduled_transfers().value("2026-04-12").rows(vec![vec!["2026-04-01".into(), "Gym".into(), "$40".into()], vec!["2026-04-12".into(), "Rent".into(), "$900".into()]])
    .on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn scheduled_transfers_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.screen().matches("text:GYM").unwrap(), "still shows {}; on screen: {:?}", "text:GYM", app.screen().texts());
    app.press("text:RENT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ST_CALENDAR".into(), "QV0S0".into()), ("ST_CONTROLS".into(), "QV1S0 | QV1S1".into()), ("ST_EMPTY".into(), "QV2S0".into()), ("ST_LABEL".into(), "QV3S0".into()), ("ST_MONTHS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5 | QV4S6 | QV4S7 | QV4S8 | QV4S9 | QV4S10 | QV4S11".into()), ("ST_WEEKDAYS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 | QV5S5 | QV5S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scheduled_transfers().value("2026-04-12").rows(vec![vec!["2026-04-01".into(), "Gym".into(), "$40".into()], vec!["2026-04-12".into(), "Rent".into(), "$900".into()]])
    .on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scheduled_transfers().value("2026-04-12").rows(vec![vec!["2026-04-01".into(), "Gym".into(), "$40".into()], vec!["2026-04-12".into(), "Rent".into(), "$900".into()]])
    .on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn scheduled_transfers_overrides_copy() {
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
