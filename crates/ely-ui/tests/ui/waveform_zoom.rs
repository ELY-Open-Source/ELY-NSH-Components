//! 1337 WaveformZoom: generated from compose; renders and answers its checks.

use ely_nsh_audio::{waveform_zoom};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(waveform_zoom().peaks(vec![0.3, 0.8, 0.5]).duration(6.0).at(1.5).on_zoom(move |z: &u32| said.set(format!("zoom {z}").into())))))
}

#[test]
fn waveform_zoom_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:×4").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:zoom 4").unwrap(), "missing {}; on screen: {:?}", "text:said:zoom 4", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WZ_STATUS".into(), "QV0S0 {zoom} {time}".into()), ("WZ_STEPS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("WZ_WAVE".into(), "QV2S0".into()), ("WZ_WORDS".into(), "QV3S0 {time} | QV3S1 {start} {end} | QV3S2 | QV3S3".into()), ("WZ_ZOOM".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(waveform_zoom().peaks(vec![0.3, 0.8, 0.5]).duration(6.0).at(1.5).on_zoom(move |z: &u32| said.set(format!("zoom {z}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(waveform_zoom().peaks(vec![0.3, 0.8, 0.5]).duration(6.0).at(1.5).on_zoom(move |z: &u32| said.set(format!("zoom {z}").into())))))
}

#[test]
fn waveform_zoom_overrides_copy() {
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
