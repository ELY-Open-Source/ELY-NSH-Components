//! 1407 CurvesPanel: generated from compose; renders and answers its checks.

use ely_nsh_video::{curves_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(curves_panel().points(vec![0.0, 0.1, 1.0, 0.9]).on_channel(move |i: &u32| said.set(format!("channel {i}").into())))))
}

#[test]
fn curves_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:GREEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:channel 2").unwrap(), "missing {}; on screen: {:?}", "text:said:channel 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CV_CHANNEL".into(), "QV0S0".into()), ("CV_CHANNELS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("CV_CURVE".into(), "QV2S0".into()), ("CV_PRESETS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4".into()), ("CV_RESET".into(), "QV4S0".into()), ("CV_WORDS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(curves_panel().points(vec![0.0, 0.1, 1.0, 0.9]).on_channel(move |i: &u32| said.set(format!("channel {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(curves_panel().points(vec![0.0, 0.1, 1.0, 0.9]).on_channel(move |i: &u32| said.set(format!("channel {i}").into())))))
}

#[test]
fn curves_panel_overrides_copy() {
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
