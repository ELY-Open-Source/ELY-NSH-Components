//! 1396 SpeedRampEditor: generated from compose; renders and answers its checks.

use ely_nsh_video::{speed_ramp_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(speed_ramp_editor().points(vec![0.0, 0.25, 1.0, 0.25]).seconds(10.0).on_blend(move |v: &bool| said.set(format!("blend {v}").into())))))
}

#[test]
fn speed_ramp_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/20.0/").unwrap(), "missing {}; on screen: {:?}", "label:/20.0/", app.screen().texts());
    app.press("text:OPTICAL FLOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:blend true").unwrap(), "missing {}; on screen: {:?}", "text:said:blend true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SR_BLEND".into(), "QV0S0".into()), ("SR_CURVE".into(), "QV1S0".into()), ("SR_LENGTH".into(), "QV2S0".into()), ("SR_PITCH".into(), "QV3S0".into()), ("SR_PRESETS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4".into()), ("SR_UNIT".into(), "QV5S0".into()), ("SR_WORDS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(speed_ramp_editor().points(vec![0.0, 0.25, 1.0, 0.25]).seconds(10.0).on_blend(move |v: &bool| said.set(format!("blend {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(speed_ramp_editor().points(vec![0.0, 0.25, 1.0, 0.25]).seconds(10.0).on_blend(move |v: &bool| said.set(format!("blend {v}").into())))))
}

#[test]
fn speed_ramp_editor_overrides_copy() {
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
