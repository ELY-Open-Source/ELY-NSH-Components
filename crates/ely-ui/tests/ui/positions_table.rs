//! 0400 PositionsTable: generated from compose; renders and answers its checks.

use ely_nsh_finance::{positions_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(positions_table().positions(vec![vec!["AAPL".into(), "LONG".into(), "100".into(), "150.00".into(), "189.30".into(), "18,930".into(), "+3,930".into()]])
    .on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn positions_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:18,930").unwrap(), "missing {}; on screen: {:?}", "text:18,930", app.screen().texts());
    app.press("text:18,930").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PT_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4 | QV0S5 | QV0S6".into()), ("PT_EMPTY".into(), "QV1S0".into()), ("PT_FILTER".into(), "QV2S0".into()), ("PT_FILTERS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("PT_LONG".into(), "QV4S0".into()), ("PT_SHORT".into(), "QV5S0".into()), ("PT_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(positions_table().positions(vec![vec!["AAPL".into(), "LONG".into(), "100".into(), "150.00".into(), "189.30".into(), "18,930".into(), "+3,930".into()]])
    .on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(positions_table().positions(vec![vec!["AAPL".into(), "LONG".into(), "100".into(), "150.00".into(), "189.30".into(), "18,930".into(), "+3,930".into()]])
    .on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn positions_table_overrides_copy() {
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
