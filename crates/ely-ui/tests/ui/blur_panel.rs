//! 1423 BlurPanel: generated from compose; renders and answers its checks.

use ely_nsh_video::{blur_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(blur_panel().radius(12.0).angle(45.0).on_kind(move |i: &u32| said.set(format!("kind {i}").into())))))
}

#[test]
fn blur_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DIRECTIONAL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:kind 3").unwrap(), "missing {}; on screen: {:?}", "text:said:kind 3", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BP_ANGLE".into(), "QV0S0".into()), ("BP_EDGES".into(), "QV1S0".into()), ("BP_KIND".into(), "QV2S0".into()), ("BP_KINDS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("BP_RADIUS".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(blur_panel().radius(12.0).angle(45.0).on_kind(move |i: &u32| said.set(format!("kind {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(blur_panel().radius(12.0).angle(45.0).on_kind(move |i: &u32| said.set(format!("kind {i}").into())))))
}

#[test]
fn blur_panel_overrides_copy() {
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
