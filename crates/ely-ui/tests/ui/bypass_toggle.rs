//! 1366 BypassToggle: generated from compose; renders and answers its checks.

use ely_nsh_audio::{bypass_toggle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(bypass_toggle().name("Reverb").checked(true).on_change(move |v: &bool| said.set(format!("in {v}").into()))))
}

#[test]
fn bypass_toggle_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Active Engaged").unwrap(), "missing {}; on screen: {:?}", "label:Active Engaged", app.screen().texts());
    app.press("label:Reverb").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:in false").unwrap(), "missing {}; on screen: {:?}", "text:said:in false", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BY_DARK".into(), "QV0S0".into()), ("BY_IN".into(), "QV1S0".into()), ("BY_LAMP".into(), "QV2S0".into()), ("BY_LIT".into(), "QV3S0".into()), ("BY_OUT".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(bypass_toggle().name("Reverb").checked(true).on_change(move |v: &bool| said.set(format!("in {v}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(bypass_toggle().name("Reverb").checked(true).on_change(move |v: &bool| said.set(format!("in {v}").into()))))
}

#[test]
fn bypass_toggle_overrides_copy() {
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
