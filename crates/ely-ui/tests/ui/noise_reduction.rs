//! 1422 NoiseReduction: generated from compose; renders and answers its checks.

use ely_nsh_video::{noise_reduction};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(noise_reduction().luma(0.4).chroma(0.6).on_frames(move |i: &u32| said.set(format!("frames {i}").into())))))
}

#[test]
fn noise_reduction_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:4").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:frames 2").unwrap(), "missing {}; on screen: {:?}", "text:said:frames 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("NR_FRAMES".into(), "QV0S0".into()), ("NR_FRAME_COUNTS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("NR_MOTION".into(), "QV2S0".into()), ("NR_RINGS".into(), "QV3S0 | QV3S1 | QV3S2 {outer} {inner}".into()), ("NR_SIDES".into(), "QV4S0 | QV4S1 | QV4S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(noise_reduction().luma(0.4).chroma(0.6).on_frames(move |i: &u32| said.set(format!("frames {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(noise_reduction().luma(0.4).chroma(0.6).on_frames(move |i: &u32| said.set(format!("frames {i}").into())))))
}

#[test]
fn noise_reduction_overrides_copy() {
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
