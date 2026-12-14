//! 1539 CameraFeed: generated from compose; renders and answers its checks.

use ely_nsh_home::{camera_feed};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(camera_feed().name("Driveway").on_snapshot(move || said.set("snap".into())))))
}

#[test]
fn camera_feed_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SNAPSHOT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:snap").unwrap(), "missing {}; on screen: {:?}", "text:said:snap", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CF_LIVE".into(), "QV0S0".into()), ("CF_PAUSE".into(), "QV1S0".into()), ("CF_PAUSED".into(), "QV2S0".into()), ("CF_PLAY".into(), "QV3S0".into()), ("CF_RECORDING".into(), "QV4S0".into()), ("CF_SNAPSHOT".into(), "QV5S0".into()), ("CF_TIME".into(), "QV6S0 {t}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(camera_feed().name("Driveway").on_snapshot(move || said.set("snap".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(camera_feed().name("Driveway").on_snapshot(move || said.set("snap".into())))))
}

#[test]
fn camera_feed_overrides_copy() {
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
