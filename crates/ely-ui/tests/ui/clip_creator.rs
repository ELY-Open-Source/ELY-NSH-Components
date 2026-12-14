//! 1494 ClipCreator: generated from compose; renders and answers its checks.

use ely_nsh_video::{ClipCreatorEvent, clip_creator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(clip_creator().on_create(move |e: &ClipCreatorEvent| { let ClipCreatorEvent::Create(_, a, b) = e; said.set(format!("create {a} {b}").into()) }))))
}

#[test]
fn clip_creator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CREATE CLIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:create 30 0").unwrap(), "missing {}; on screen: {:?}", "text:said:create 30 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CC_CREATE".into(), "QV0S0".into()), ("CC_LIVE".into(), "QV1S0".into()), ("CC_PAUSE".into(), "QV2S0".into()), ("CC_PAUSED".into(), "QV3S0".into()), ("CC_PLACEHOLDER".into(), "QV4S0".into()), ("CC_PLAY".into(), "QV5S0".into()), ("CC_RANGE".into(), "QV6S0".into()), ("CC_SECONDS".into(), "QV7S0 {value}".into()), ("CC_SOURCE".into(), "QV8S0".into()), ("CC_THUMBS".into(), "QV9S0 | QV9S1".into()), ("CC_TIMECODE".into(), "QV10S0 {t}".into()), ("CC_TITLE".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(clip_creator().on_create(move |e: &ClipCreatorEvent| { let ClipCreatorEvent::Create(_, a, b) = e; said.set(format!("create {a} {b}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(clip_creator().on_create(move |e: &ClipCreatorEvent| { let ClipCreatorEvent::Create(_, a, b) = e; said.set(format!("create {a} {b}").into()) }))))
}

#[test]
fn clip_creator_overrides_copy() {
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
