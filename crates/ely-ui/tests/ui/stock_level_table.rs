//! 0741 StockLevelTable: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{stock_level_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_level_table().rows(vec![vec!["LP-1".into(), "OAK LAMP".into(), "40".into(), "10".into()], vec!["RG-2".into(), "SORA RUG".into(), "0".into(), "5".into()]]).levels(vec![0, 2])))
}

#[test]
fn stock_level_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:OAK LAMP").unwrap(), "missing {}; on screen: {:?}", "text:OAK LAMP", app.screen().texts());
    app.press("text:OUT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:OAK LAMP").unwrap(), "still shows {}; on screen: {:?}", "text:OAK LAMP", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SL_CLEAR".into(), "QV0S0".into()), ("SL_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("SL_EMPTY".into(), "QV2S0".into()), ("SL_LABEL".into(), "QV3S0".into()), ("SL_LEVELS".into(), "QV4S0".into()), ("SL_LEVEL_NAMES".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("SL_PLACEHOLDER".into(), "QV6S0".into()), ("SL_SEARCH".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_level_table().rows(vec![vec!["LP-1".into(), "OAK LAMP".into(), "40".into(), "10".into()], vec!["RG-2".into(), "SORA RUG".into(), "0".into(), "5".into()]]).levels(vec![0, 2])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_level_table().rows(vec![vec!["LP-1".into(), "OAK LAMP".into(), "40".into(), "10".into()], vec!["RG-2".into(), "SORA RUG".into(), "0".into(), "5".into()]]).levels(vec![0, 2])))
}

#[test]
fn stock_level_table_overrides_copy() {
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
