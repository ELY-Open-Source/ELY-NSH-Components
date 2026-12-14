//! 1406 ColorWheels: generated from compose; renders and answers its checks.

use ely_nsh_video::{ColorWheelsEvent, color_wheels};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(color_wheels().values(vec![0.5, 0.5, 0.5, 0.5, 0.5, 0.5]).levels(vec![0.0, 0.0, 0.0]).on_level(move |e: &ColorWheelsEvent| if let ColorWheelsEvent::Level(i, _) = e { said.set(format!("level {i}").into()) }))))
}

#[test]
fn color_wheels_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Lift/").unwrap(), "missing {}; on screen: {:?}", "label:/Lift/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CW_LEVEL".into(), "QV0S0 {wheel}".into()), ("CW_WHEELS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("CW_WORDS".into(), "QV2S0 | QV2S1 | QV2S2 {x} {y} | QV2S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(color_wheels().values(vec![0.5, 0.5, 0.5, 0.5, 0.5, 0.5]).levels(vec![0.0, 0.0, 0.0]).on_level(move |e: &ColorWheelsEvent| if let ColorWheelsEvent::Level(i, _) = e { said.set(format!("level {i}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(color_wheels().values(vec![0.5, 0.5, 0.5, 0.5, 0.5, 0.5]).levels(vec![0.0, 0.0, 0.0]).on_level(move |e: &ColorWheelsEvent| if let ColorWheelsEvent::Level(i, _) = e { said.set(format!("level {i}").into()) }))))
}

#[test]
fn color_wheels_overrides_copy() {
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
