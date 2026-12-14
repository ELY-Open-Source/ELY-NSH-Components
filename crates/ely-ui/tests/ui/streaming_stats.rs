//! 1386 StreamingStats: generated from compose; renders and answers its checks.

use ely_nsh_audio::{streaming_stats};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(streaming_stats().total("184K").delta("+12%").days(vec!["Mon".into(), "Tue".into()]).daily(vec![4100.0, 5200.0]).countries(vec![vec!["Norway".into(), "41K".into(), "22%".into()]]).on_select(move |i: &u32| said.set(format!("row {i}").into())))))
}

#[test]
fn streaming_stats_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:184K").unwrap(), "missing {}; on screen: {:?}", "text:184K", app.screen().texts());
    app.press("text:Norway").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:row 0").unwrap(), "missing {}; on screen: {:?}", "text:said:row 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SR_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("SR_DAILY".into(), "QV1S0".into()), ("SR_DOWN".into(), "QV2S0 {delta}".into()), ("SR_EMPTY".into(), "QV3S0".into()), ("SR_PERIOD".into(), "QV4S0".into()), ("SR_SERIES".into(), "QV5S0".into()), ("SR_SORT".into(), "QV6S0 {column}".into()), ("SR_TABLE".into(), "QV7S0".into()), ("SR_TOTAL".into(), "QV8S0".into()), ("SR_UNIT".into(), "QV9S0".into()), ("SR_UP".into(), "QV10S0 {delta}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(streaming_stats().total("184K").delta("+12%").days(vec!["Mon".into(), "Tue".into()]).daily(vec![4100.0, 5200.0]).countries(vec![vec!["Norway".into(), "41K".into(), "22%".into()]]).on_select(move |i: &u32| said.set(format!("row {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(streaming_stats().total("184K").delta("+12%").days(vec!["Mon".into(), "Tue".into()]).daily(vec![4100.0, 5200.0]).countries(vec![vec!["Norway".into(), "41K".into(), "22%".into()]]).on_select(move |i: &u32| said.set(format!("row {i}").into())))))
}

#[test]
fn streaming_stats_overrides_copy() {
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
