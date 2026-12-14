//! 1471 WatermarkSettings: generated from compose; renders and answers its checks.

use ely_nsh_video::{watermark_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(watermark_settings().text("CONFIDENTIAL").opacity(30.0).on_viewer(move |v: &bool| said.set(format!("viewer {v}").into())))))
}

#[test]
fn watermark_settings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BURN VIEWER EMAIL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:viewer true").unwrap(), "missing {}; on screen: {:?}", "text:said:viewer true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WM_OPACITY".into(), "QV0S0".into()), ("WM_PERCENT".into(), "QV1S0 {value}".into()), ("WM_PLACEHOLDER".into(), "QV2S0".into()), ("WM_PLACES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4".into()), ("WM_POSITION".into(), "QV4S0".into()), ("WM_TEXT".into(), "QV5S0".into()), ("WM_VIEWER".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(watermark_settings().text("CONFIDENTIAL").opacity(30.0).on_viewer(move |v: &bool| said.set(format!("viewer {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(watermark_settings().text("CONFIDENTIAL").opacity(30.0).on_viewer(move |v: &bool| said.set(format!("viewer {v}").into())))))
}

#[test]
fn watermark_settings_overrides_copy() {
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
