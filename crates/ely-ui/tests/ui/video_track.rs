//! 1388 VideoTrack: generated from compose; renders and answers its checks.

use ely_nsh_video::{video_track};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(video_track().name("V1").clips(vec!["Intro".into(), "Pier".into()]).starts(vec![1, 9]).lengths(vec![8, 6]).at(4).on_lock(move |v: &bool| said.set(format!("lock {v}").into())))))
}

#[test]
fn video_track_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:V1").unwrap(), "missing {}; on screen: {:?}", "text:V1", app.screen().texts());
    app.press("text:LOCK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:lock true").unwrap(), "missing {}; on screen: {:?}", "text:said:lock true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VK_BAR".into(), "QV0S0 {task} {start} {end}".into()), ("VK_HIDE".into(), "QV1S0".into()), ("VK_LOCK".into(), "QV2S0".into()), ("VK_MARKS".into(), "QV3S0 | QV3S1 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(video_track().name("V1").clips(vec!["Intro".into(), "Pier".into()]).starts(vec![1, 9]).lengths(vec![8, 6]).at(4).on_lock(move |v: &bool| said.set(format!("lock {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(video_track().name("V1").clips(vec!["Intro".into(), "Pier".into()]).starts(vec![1, 9]).lengths(vec![8, 6]).at(4).on_lock(move |v: &bool| said.set(format!("lock {v}").into())))))
}

#[test]
fn video_track_overrides_copy() {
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
