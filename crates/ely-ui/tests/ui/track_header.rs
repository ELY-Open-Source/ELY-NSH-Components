//! 1274 TrackHeader: generated from compose; renders and answers its checks.

use ely_nsh_audio::{track_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(track_header().name("Drums").volume(0.8).on_key(move |e: &ely_nsh_audio::TrackHeaderEvent| { if let ely_nsh_audio::TrackHeaderEvent::Key(k, on) = e { said.set(format!("key {k} {on}").into()) } }))))
}

#[test]
fn track_header_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:DRUMS").unwrap(), "missing {}; on screen: {:?}", "text:DRUMS", app.screen().texts());
    app.press("text:SOLO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 1 true").unwrap(), "missing {}; on screen: {:?}", "text:said:key 1 true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TH_IDLE".into(), "QV0S0".into()), ("TH_KEYS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("TH_PLAYING".into(), "QV2S0".into()), ("TH_VOLUME".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(track_header().name("Drums").volume(0.8).on_key(move |e: &ely_nsh_audio::TrackHeaderEvent| { if let ely_nsh_audio::TrackHeaderEvent::Key(k, on) = e { said.set(format!("key {k} {on}").into()) } }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(track_header().name("Drums").volume(0.8).on_key(move |e: &ely_nsh_audio::TrackHeaderEvent| { if let ely_nsh_audio::TrackHeaderEvent::Key(k, on) = e { said.set(format!("key {k} {on}").into()) } }))))
}

#[test]
fn track_header_overrides_copy() {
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
