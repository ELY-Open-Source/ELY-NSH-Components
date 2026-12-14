//! 2108 PhotoMode: generated from compose; renders and answers its checks.

use ely_nsh_game::{photo_mode};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(photo_mode().fov(60.0).on_capture(move || said.set("snap".into())))))
}

#[test]
fn photo_mode_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Take screenshot").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:snap").unwrap(), "missing {}; on screen: {:?}", "text:said:snap", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PH_CAPTURE".into(), "QV0S0".into()), ("PH_DEGREES".into(), "QV1S0 {value}".into()), ("PH_EV".into(), "QV2S0 {value}".into()), ("PH_EXPOSURE".into(), "QV3S0".into()), ("PH_FILTER".into(), "QV4S0".into()), ("PH_FILTERS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("PH_FOCUS".into(), "QV6S0".into()), ("PH_FOV".into(), "QV7S0 {n}".into()), ("PH_FOV_LABEL".into(), "QV8S0".into()), ("PH_METRES".into(), "QV9S0 {value}".into()), ("PH_TITLE".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(photo_mode().fov(60.0).on_capture(move || said.set("snap".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(photo_mode().fov(60.0).on_capture(move || said.set("snap".into())))))
}

#[test]
fn photo_mode_overrides_copy() {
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
