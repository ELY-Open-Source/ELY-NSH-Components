//! 2146 SpectatorControls: generated from compose; renders and answers its checks.

use ely_nsh_game::{spectator_controls};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(spectator_controls().players(vec!["Ana".into()]).length(600.0).speed(1.0).on_camera(move |i: &u32| said.set(format!("camera {i}").into())))))
}

#[test]
fn spectator_controls_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FREE CAM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:camera 2").unwrap(), "missing {}; on screen: {:?}", "text:said:camera 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SE_CAMERA".into(), "QV0S0".into()), ("SE_CAMERAS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("SE_CHECKED".into(), "QV2S0 {item}".into()), ("SE_FOLLOW".into(), "QV3S0".into()), ("SE_KEYS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5".into()), ("SE_NORMAL".into(), "QV5S0".into()), ("SE_REPLAY".into(), "QV6S0".into()), ("SE_SPEED".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(spectator_controls().players(vec!["Ana".into()]).length(600.0).speed(1.0).on_camera(move |i: &u32| said.set(format!("camera {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(spectator_controls().players(vec!["Ana".into()]).length(600.0).speed(1.0).on_camera(move |i: &u32| said.set(format!("camera {i}").into())))))
}

#[test]
fn spectator_controls_overrides_copy() {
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
