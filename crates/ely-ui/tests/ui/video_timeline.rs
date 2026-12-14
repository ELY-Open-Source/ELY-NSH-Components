//! 1387 VideoTimeline: generated from compose; renders and answers its checks.

use ely_nsh_video::{video_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(video_timeline().tracks(vec!["V1".into(), "A1".into()]).clips(vec!["Intro".into()]).blocks(vec![0, 0, 0, 8]).at(30.0).duration(120.0).on_zoom(move |i: &u32| said.set(format!("zoom {i}").into())))))
}

#[test]
fn video_timeline_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/00:00:30:00/").unwrap(), "missing {}; on screen: {:?}", "label:/00:00:30:00/", app.screen().texts());
    app.press("text:1M").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:zoom 1").unwrap(), "missing {}; on screen: {:?}", "text:said:zoom 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VT_LOADED".into(), "QV0S0".into()), ("VT_RULER".into(), "QV1S0".into()), ("VT_TIMECODE".into(), "QV2S0".into()), ("VT_TRACKS".into(), "QV3S0".into()), ("VT_WORDS".into(), "QV4S0 {bars} | QV4S1 {section} {track} {bar}".into()), ("VT_ZOOM".into(), "QV5S0".into()), ("VT_ZOOMS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(video_timeline().tracks(vec!["V1".into(), "A1".into()]).clips(vec!["Intro".into()]).blocks(vec![0, 0, 0, 8]).at(30.0).duration(120.0).on_zoom(move |i: &u32| said.set(format!("zoom {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(video_timeline().tracks(vec!["V1".into(), "A1".into()]).clips(vec!["Intro".into()]).blocks(vec![0, 0, 0, 8]).at(30.0).duration(120.0).on_zoom(move |i: &u32| said.set(format!("zoom {i}").into())))))
}

#[test]
fn video_timeline_overrides_copy() {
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
