//! 1727 ConnectivityStatus: generated from compose; renders and answers its checks.

use ely_nsh_car::{connectivity_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(connectivity_status().bars(4).connected(true).on_hotspot(move |v: &bool| said.set(format!("hotspot {v}").into())))))
}

#[test]
fn connectivity_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/In-car Wi-Fi/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:hotspot true").unwrap(), "missing {}; on screen: {:?}", "text:said:hotspot true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CN_BARS".into(), "QV0S0 | QV0S1 {bars} {total}".into()), ("CN_HOTSPOT".into(), "QV1S0".into()), ("CN_ITEMS".into(), "QV2S0 | QV2S1".into()), ("CN_LABEL".into(), "QV3S0".into()), ("CN_OFF".into(), "QV4S0".into()), ("CN_OFFLINE".into(), "QV5S0".into()), ("CN_ON".into(), "QV6S0".into()), ("CN_ONLINE".into(), "QV7S0".into()), ("CN_SIGNAL".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(connectivity_status().bars(4).connected(true).on_hotspot(move |v: &bool| said.set(format!("hotspot {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(connectivity_status().bars(4).connected(true).on_hotspot(move |v: &bool| said.set(format!("hotspot {v}").into())))))
}

#[test]
fn connectivity_status_overrides_copy() {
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
