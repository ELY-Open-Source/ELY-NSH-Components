//! 1379 SleepTimer: generated from compose; renders and answers its checks.

use ely_nsh_audio::{sleep_timer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sleep_timer().left(12.0).total(30.0).on_set(move |m: &u32| said.set(format!("set {m}").into())))))
}

#[test]
fn sleep_timer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/12/").unwrap(), "missing {}; on screen: {:?}", "text:/12/", app.screen().texts());
    app.press("text:45M").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:set 45").unwrap(), "missing {}; on screen: {:?}", "text:said:set 45", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ST_CANCEL".into(), "QV0S0".into()), ("ST_LEFT".into(), "QV1S0 {n}".into()), ("ST_PERCENT".into(), "QV2S0 {value}".into()), ("ST_PICK".into(), "QV3S0".into()), ("ST_RING".into(), "QV4S0".into()), ("ST_TIMES".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sleep_timer().left(12.0).total(30.0).on_set(move |m: &u32| said.set(format!("set {m}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sleep_timer().left(12.0).total(30.0).on_set(move |m: &u32| said.set(format!("set {m}").into())))))
}

#[test]
fn sleep_timer_overrides_copy() {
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
