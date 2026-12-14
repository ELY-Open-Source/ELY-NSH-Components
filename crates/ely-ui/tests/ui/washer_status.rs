//! 1515 WasherStatus: generated from compose; renders and answers its checks.

use ely_nsh_home::{washer_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(washer_status().program("Cotton 40°").stage(1).left("0:42").on_pause(move || said.set("pause".into())))))
}

#[test]
fn washer_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PAUSE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pause").unwrap(), "missing {}; on screen: {:?}", "text:said:pause", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WS_COMPLETE".into(), "QV0S0".into()), ("WS_CURRENT".into(), "QV1S0".into()), ("WS_LEFT".into(), "QV2S0".into()), ("WS_PAUSE".into(), "QV3S0".into()), ("WS_STAGES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("WS_STEP".into(), "QV5S0 {n} {total} {name} {state}".into()), ("WS_UPCOMING".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(washer_status().program("Cotton 40°").stage(1).left("0:42").on_pause(move || said.set("pause".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(washer_status().program("Cotton 40°").stage(1).left("0:42").on_pause(move || said.set("pause".into())))))
}

#[test]
fn washer_status_overrides_copy() {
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
