//! 1487 AudioMixerLive: generated from compose; renders and answers its checks.

use ely_nsh_video::{audio_mixer_live};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audio_mixer_live().inputs(vec!["Host".into(), "Guest".into()]).levels(vec![-12.0, -18.0]).gains(vec![0.0, -3.0, 0.0]))))
}

#[test]
fn audio_mixer_live_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/host/i").unwrap(), "missing {}; on screen: {:?}", "text:/host/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AM_FADERS".into(), "QV0S0".into()), ("AM_METERS".into(), "QV1S0".into()), ("AM_METER_WORDS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 {value}".into()), ("AM_WORDS".into(), "QV3S0 | QV3S1 {value}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audio_mixer_live().inputs(vec!["Host".into(), "Guest".into()]).levels(vec![-12.0, -18.0]).gains(vec![0.0, -3.0, 0.0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audio_mixer_live().inputs(vec!["Host".into(), "Guest".into()]).levels(vec![-12.0, -18.0]).gains(vec![0.0, -3.0, 0.0]))))
}

#[test]
fn audio_mixer_live_overrides_copy() {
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
