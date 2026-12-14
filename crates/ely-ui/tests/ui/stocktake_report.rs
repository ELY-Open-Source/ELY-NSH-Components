//! 0759 StocktakeReport: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{stocktake_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stocktake_report().values(vec!["1240".into(), "-36".into(), "-412 EUR".into()]).accuracy(98.2).rows(vec![vec!["LP-1".into(), "40".into(), "36".into(), "-4".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn stocktake_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LP-1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ST_ACCURACY".into(), "QV0S0".into()), ("ST_APPROVE".into(), "QV1S0".into()), ("ST_COLUMNS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("ST_EMPTY".into(), "QV3S0".into()), ("ST_FORMAT".into(), "QV4S0 {value}".into()), ("ST_NAMES".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("ST_READINGS".into(), "QV6S0".into()), ("ST_TITLE".into(), "QV7S0".into()), ("ST_VARIANCES".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stocktake_report().values(vec!["1240".into(), "-36".into(), "-412 EUR".into()]).accuracy(98.2).rows(vec![vec!["LP-1".into(), "40".into(), "36".into(), "-4".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stocktake_report().values(vec!["1240".into(), "-36".into(), "-412 EUR".into()]).accuracy(98.2).rows(vec![vec!["LP-1".into(), "40".into(), "36".into(), "-4".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn stocktake_report_overrides_copy() {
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
