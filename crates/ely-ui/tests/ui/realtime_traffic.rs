//! 2062 RealtimeTraffic: generated from compose; renders and answers its checks.

use ely_nsh_media::{realtime_traffic};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(realtime_traffic().now("12,480").change("+6%"))))
}

#[test]
fn realtime_traffic_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/12,480/").unwrap(), "missing {}; on screen: {:?}", "text:/12,480/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RT_CHART".into(), "QV0S0".into()), ("RT_DOWN".into(), "QV1S0 {delta}".into()), ("RT_NOW".into(), "QV2S0".into()), ("RT_PERIOD".into(), "QV3S0".into()), ("RT_SERIES".into(), "QV4S0".into()), ("RT_SHARE".into(), "QV5S0".into()), ("RT_SOURCES".into(), "QV6S0".into()), ("RT_UP".into(), "QV7S0 {delta}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(realtime_traffic().now("12,480").change("+6%"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(realtime_traffic().now("12,480").change("+6%"))))
}

#[test]
fn realtime_traffic_overrides_copy() {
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
