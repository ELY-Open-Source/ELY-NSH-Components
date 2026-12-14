//! 1335 PunchInOut: generated from compose; renders and answers its checks.

use ely_nsh_audio::{punch_in_out};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(punch_in_out().start(9.0).end(12.0).total(64.0).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn punch_in_out_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:IN & OUT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mode 2").unwrap(), "missing {}; on screen: {:?}", "text:said:mode 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PI_ARMED".into(), "QV0S0".into()), ("PI_ARMED_OFF".into(), "QV1S0".into()), ("PI_ARMED_ON".into(), "QV2S0".into()), ("PI_BAR".into(), "QV3S0 {value}".into()), ("PI_BARS".into(), "QV4S0".into()), ("PI_MODE".into(), "QV5S0".into()), ("PI_MODES".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("PI_RANGE".into(), "QV7S0 {start} {end}".into()), ("PI_THUMBS".into(), "QV8S0 | QV8S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(punch_in_out().start(9.0).end(12.0).total(64.0).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(punch_in_out().start(9.0).end(12.0).total(64.0).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn punch_in_out_overrides_copy() {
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
