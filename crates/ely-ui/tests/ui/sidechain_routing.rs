//! 1305 SidechainRouting: generated from compose; renders and answers its checks.

use ely_nsh_audio::{sidechain_routing};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sidechain_routing().sources(vec!["Kick".into(), "Snare".into()]).filter(80.0).level(0.5).on_listen(move |v: &bool| said.set(format!("listen {v}").into())))))
}

#[test]
fn sidechain_routing_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:AUDITION KEY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:listen true").unwrap(), "missing {}; on screen: {:?}", "text:said:listen true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SC_CHECKED".into(), "QV0S0 {item}".into()), ("SC_FILTER".into(), "QV1S0".into()), ("SC_FILTER_VALUE".into(), "QV2S0 {value}".into()), ("SC_LEVEL".into(), "QV3S0".into()), ("SC_LEVEL_READOUT".into(), "QV4S0 {value}".into()), ("SC_LISTEN".into(), "QV5S0".into()), ("SC_PICK".into(), "QV6S0".into()), ("SC_SOURCE".into(), "QV7S0".into()), ("SC_TITLE".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sidechain_routing().sources(vec!["Kick".into(), "Snare".into()]).filter(80.0).level(0.5).on_listen(move |v: &bool| said.set(format!("listen {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sidechain_routing().sources(vec!["Kick".into(), "Snare".into()]).filter(80.0).level(0.5).on_listen(move |v: &bool| said.set(format!("listen {v}").into())))))
}

#[test]
fn sidechain_routing_overrides_copy() {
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
