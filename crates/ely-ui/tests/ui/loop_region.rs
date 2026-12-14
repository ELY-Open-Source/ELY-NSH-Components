//! 1282 LoopRegion: generated from compose; renders and answers its checks.

use ely_nsh_audio::{loop_region};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(loop_region().start(4).end(12).total(32).on_change(move |e: &ely_nsh_audio::LoopRegionEvent| { if let ely_nsh_audio::LoopRegionEvent::Change(a, b) = e { said.set(format!("loop {a} {b}").into()) } }))))
}

#[test]
fn loop_region_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:HALVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:loop 4 8").unwrap(), "missing {}; on screen: {:?}", "text:said:loop 4 8", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LR_BRACE".into(), "QV0S0".into()), ("LR_KEYS".into(), "QV1S0 | QV1S1".into()), ("LR_LOOP".into(), "QV2S0".into()), ("LR_OFF".into(), "QV3S0".into()), ("LR_ON".into(), "QV4S0".into()), ("LR_RESIZE".into(), "QV5S0".into()), ("LR_WORDS".into(), "QV6S0 | QV6S1 | QV6S2 {start} {end} | QV6S3 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(loop_region().start(4).end(12).total(32).on_change(move |e: &ely_nsh_audio::LoopRegionEvent| { if let ely_nsh_audio::LoopRegionEvent::Change(a, b) = e { said.set(format!("loop {a} {b}").into()) } }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(loop_region().start(4).end(12).total(32).on_change(move |e: &ely_nsh_audio::LoopRegionEvent| { if let ely_nsh_audio::LoopRegionEvent::Change(a, b) = e { said.set(format!("loop {a} {b}").into()) } }))))
}

#[test]
fn loop_region_overrides_copy() {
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
