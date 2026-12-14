//! 1389 AudioTrackLane: generated from compose; renders and answers its checks.

use ely_nsh_video::{audio_track_lane};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audio_track_lane().name("A1").peaks(vec![0.2, 0.8, 0.4]).at(2.0).duration(12.0).level(-12.0).on_mute(move |v: &bool| said.set(format!("mute {v}").into())))))
}

#[test]
fn audio_track_lane_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:A1").unwrap(), "missing {}; on screen: {:?}", "text:A1", app.screen().texts());
    app.press("label:/Mute track/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mute true").unwrap(), "missing {}; on screen: {:?}", "text:said:mute true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AT_CLEAN".into(), "QV0S0".into()), ("AT_CLIP".into(), "QV1S0".into()), ("AT_CLIPPING".into(), "QV2S0".into()), ("AT_LEVEL".into(), "QV3S0".into()), ("AT_METER_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 {value}".into()), ("AT_MUTE".into(), "QV5S0".into()), ("AT_MUTED".into(), "QV6S0".into()), ("AT_OPEN".into(), "QV7S0".into()), ("AT_WORDS".into(), "QV8S0 {time} | QV8S1 {start} {end} | QV8S2 | QV8S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audio_track_lane().name("A1").peaks(vec![0.2, 0.8, 0.4]).at(2.0).duration(12.0).level(-12.0).on_mute(move |v: &bool| said.set(format!("mute {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audio_track_lane().name("A1").peaks(vec![0.2, 0.8, 0.4]).at(2.0).duration(12.0).level(-12.0).on_mute(move |v: &bool| said.set(format!("mute {v}").into())))))
}

#[test]
fn audio_track_lane_overrides_copy() {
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
