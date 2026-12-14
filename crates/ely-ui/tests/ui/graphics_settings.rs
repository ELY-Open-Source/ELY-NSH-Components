//! 2096 GraphicsSettings: generated from compose; renders and answers its checks.

use ely_nsh_game::{graphics_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(graphics_settings().preset(2).scale(80.0).fov(90.0).on_apply(move || said.set("apply".into())))))
}

#[test]
fn graphics_settings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:APPLY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:apply").unwrap(), "missing {}; on screen: {:?}", "text:said:apply", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GS_APPLY".into(), "QV0S0".into()), ("GS_CAP".into(), "QV1S0".into()), ("GS_CAPS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("GS_CHECKED".into(), "QV3S0 {item}".into()), ("GS_DEGREES".into(), "QV4S0 {value}".into()), ("GS_EFFECTS".into(), "QV5S0".into()), ("GS_EFFECT_NAMES".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into()), ("GS_FOV".into(), "QV7S0".into()), ("GS_PERCENT".into(), "QV8S0 {value}".into()), ("GS_PRESET".into(), "QV9S0".into()), ("GS_PRESETS".into(), "QV10S0 | QV10S1 | QV10S2 | QV10S3".into()), ("GS_SCALE".into(), "QV11S0".into()), ("GS_TITLE".into(), "QV12S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(graphics_settings().preset(2).scale(80.0).fov(90.0).on_apply(move || said.set("apply".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(graphics_settings().preset(2).scale(80.0).fov(90.0).on_apply(move || said.set("apply".into())))))
}

#[test]
fn graphics_settings_overrides_copy() {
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
