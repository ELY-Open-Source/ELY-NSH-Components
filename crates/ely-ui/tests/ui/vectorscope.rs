//! 1410 Vectorscope: generated from compose; renders and answers its checks.

use ely_nsh_video::{vectorscope};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vectorscope().values(vec![30.0, 12.0, 8.0, 20.0, 15.0, 40.0]).on_zoom(move |i: &u32| said.set(format!("zoom {i}").into())))))
}

#[test]
fn vectorscope_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:2×").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:zoom 1").unwrap(), "missing {}; on screen: {:?}", "text:said:zoom 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VS_SCOPE".into(), "QV0S0".into()), ("VS_SERIES".into(), "QV1S0".into()), ("VS_SKIN".into(), "QV2S0".into()), ("VS_TARGETS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5".into()), ("VS_ZOOM".into(), "QV4S0".into()), ("VS_ZOOMS".into(), "QV5S0 | QV5S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vectorscope().values(vec![30.0, 12.0, 8.0, 20.0, 15.0, 40.0]).on_zoom(move |i: &u32| said.set(format!("zoom {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vectorscope().values(vec![30.0, 12.0, 8.0, 20.0, 15.0, 40.0]).on_zoom(move |i: &u32| said.set(format!("zoom {i}").into())))))
}

#[test]
fn vectorscope_overrides_copy() {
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
