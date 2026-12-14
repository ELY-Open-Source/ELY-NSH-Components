//! 1334 CountInToggle: generated from compose; renders and answers its checks.

use ely_nsh_audio::{count_in_toggle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(count_in_toggle().bars(vec!["1".into(), "2".into()]).beat(9).on_toggle(move |v: &bool| said.set(format!("count {v}").into())))))
}

#[test]
fn count_in_toggle_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Count-in").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:count true").unwrap(), "missing {}; on screen: {:?}", "text:said:count true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CI_BARS".into(), "QV0S0".into()), ("CI_BEAT_OFF".into(), "QV1S0".into()), ("CI_BEAT_ON".into(), "QV2S0".into()), ("CI_COUNT".into(), "QV3S0".into()), ("CI_OFF".into(), "QV4S0".into()), ("CI_ON".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(count_in_toggle().bars(vec!["1".into(), "2".into()]).beat(9).on_toggle(move |v: &bool| said.set(format!("count {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(count_in_toggle().bars(vec!["1".into(), "2".into()]).beat(9).on_toggle(move |v: &bool| said.set(format!("count {v}").into())))))
}

#[test]
fn count_in_toggle_overrides_copy() {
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
