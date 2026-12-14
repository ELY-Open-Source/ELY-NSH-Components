//! 2589 EvalRunTable: generated from compose; renders and answers its checks.

use ely_nsh_ai::{eval_run_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(eval_run_table().score("0.84").delta("+0.03").trend(vec![0.8, 0.84]).rows(vec![vec!["R-12".into(), "Atlas".into(), "0.84".into(), "91%".into(), "May 9".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn eval_run_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:R-12").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EV_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4".into()), ("EV_DOWN".into(), "QV1S0 {delta}".into()), ("EV_EMPTY".into(), "QV2S0".into()), ("EV_LATEST".into(), "QV3S0".into()), ("EV_PERIOD".into(), "QV4S0".into()), ("EV_SORT".into(), "QV5S0 {column}".into()), ("EV_TITLE".into(), "QV6S0".into()), ("EV_UP".into(), "QV7S0 {delta}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(eval_run_table().score("0.84").delta("+0.03").trend(vec![0.8, 0.84]).rows(vec![vec!["R-12".into(), "Atlas".into(), "0.84".into(), "91%".into(), "May 9".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(eval_run_table().score("0.84").delta("+0.03").trend(vec![0.8, 0.84]).rows(vec![vec!["R-12".into(), "Atlas".into(), "0.84".into(), "91%".into(), "May 9".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn eval_run_table_overrides_copy() {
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
