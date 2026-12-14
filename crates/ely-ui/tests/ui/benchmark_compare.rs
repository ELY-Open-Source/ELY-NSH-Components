//! 0409 BenchmarkCompare: generated from compose; renders and answers its checks.

use ely_nsh_finance::{benchmark_compare};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(benchmark_compare().portfolio(vec![0.0, 12.0]).benchmarks(vec![vec![0.0, 9.0]]).names(vec!["SPX".into()])))
}

#[test]
fn benchmark_compare_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:+3.00").unwrap(), "missing {}; on screen: {:?}", "text:+3.00", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BC_BENCHMARK".into(), "QV0S0".into()), ("BC_PORTFOLIO".into(), "QV1S0".into()), ("BC_STATS".into(), "QV2S0".into()), ("BC_STAT_NAMES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("BC_TITLE".into(), "QV4S0".into()), ("BC_UNIT".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(benchmark_compare().portfolio(vec![0.0, 12.0]).benchmarks(vec![vec![0.0, 9.0]]).names(vec!["SPX".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(benchmark_compare().portfolio(vec![0.0, 12.0]).benchmarks(vec![vec![0.0, 9.0]]).names(vec!["SPX".into()])))
}

#[test]
fn benchmark_compare_overrides_copy() {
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
