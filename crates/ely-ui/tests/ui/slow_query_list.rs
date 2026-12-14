//! 1230 SlowQueryList: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{slow_query_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(slow_query_list().queries(vec!["select a".into(), "select b".into()]).means(vec![900.0, 30.0]).calls(vec![2, 5000]).on_select(move |i: &u32| said.set(format!("q {i}").into())))))
}

#[test]
fn slow_query_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CALL COUNT").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SELECT B").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:q 1").unwrap(), "missing {}; on screen: {:?}", "text:said:q 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SL_COPY".into(), "QV0S0".into()), ("SL_LABEL".into(), "QV1S0".into()), ("SL_LINE".into(), "QV2S0 {ms} {n}".into()), ("SL_NONE".into(), "QV3S0".into()), ("SL_QUERY".into(), "QV4S0".into()), ("SL_SORT".into(), "QV5S0".into()), ("SL_SORTS".into(), "QV6S0 | QV6S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(slow_query_list().queries(vec!["select a".into(), "select b".into()]).means(vec![900.0, 30.0]).calls(vec![2, 5000]).on_select(move |i: &u32| said.set(format!("q {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(slow_query_list().queries(vec!["select a".into(), "select b".into()]).means(vec![900.0, 30.0]).calls(vec![2, 5000]).on_select(move |i: &u32| said.set(format!("q {i}").into())))))
}

#[test]
fn slow_query_list_overrides_copy() {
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
