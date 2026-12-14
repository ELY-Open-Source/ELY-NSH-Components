//! 1290 TakeLanes: generated from compose; renders and answers its checks.

use ely_nsh_audio::{take_lanes};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(take_lanes().takes(vec!["Take 1".into(), "Take 2".into()]).peaks(vec![vec![0.2, 0.6], vec![0.5, 0.9]]).duration(8.0).on_keep(move |i: &u32| said.set(format!("keep {i}").into())))))
}

#[test]
fn take_lanes_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TAKE 2").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:KEEP TAKE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:keep 1").unwrap(), "missing {}; on screen: {:?}", "text:said:keep 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TK_KEEP".into(), "QV0S0".into()), ("TK_RATING".into(), "QV1S0".into()), ("TK_STAR".into(), "QV2S0 {n} {total}".into()), ("TK_STARS".into(), "QV3S0 {n} {total}".into()), ("TK_TAKES".into(), "QV4S0".into()), ("TK_WORDS".into(), "QV5S0 {time} | QV5S1 {start} {end} | QV5S2 | QV5S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(take_lanes().takes(vec!["Take 1".into(), "Take 2".into()]).peaks(vec![vec![0.2, 0.6], vec![0.5, 0.9]]).duration(8.0).on_keep(move |i: &u32| said.set(format!("keep {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(take_lanes().takes(vec!["Take 1".into(), "Take 2".into()]).peaks(vec![vec![0.2, 0.6], vec![0.5, 0.9]]).duration(8.0).on_keep(move |i: &u32| said.set(format!("keep {i}").into())))))
}

#[test]
fn take_lanes_overrides_copy() {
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
