//! 1295 SendKnobs: generated from compose; renders and answers its checks.

use ely_nsh_audio::{send_knobs};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(send_knobs().sends(vec!["Verb".into(), "Echo".into()]).levels(vec![0.3, 0.1]).taps(vec![0, 1]).on_tap(move |e: &ely_nsh_audio::SendKnobsEvent| { if let ely_nsh_audio::SendKnobsEvent::Tap(i, k) = e { said.set(format!("tap {i} {k}").into()) } }))))
}

#[test]
fn send_knobs_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PRE >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tap 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:tap 0 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SK_TAP".into(), "QV0S0".into()), ("SK_TAPS".into(), "QV1S0 | QV1S1".into()), ("SK_TITLE".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(send_knobs().sends(vec!["Verb".into(), "Echo".into()]).levels(vec![0.3, 0.1]).taps(vec![0, 1]).on_tap(move |e: &ely_nsh_audio::SendKnobsEvent| { if let ely_nsh_audio::SendKnobsEvent::Tap(i, k) = e { said.set(format!("tap {i} {k}").into()) } }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(send_knobs().sends(vec!["Verb".into(), "Echo".into()]).levels(vec![0.3, 0.1]).taps(vec![0, 1]).on_tap(move |e: &ely_nsh_audio::SendKnobsEvent| { if let ely_nsh_audio::SendKnobsEvent::Tap(i, k) = e { said.set(format!("tap {i} {k}").into()) } }))))
}

#[test]
fn send_knobs_overrides_copy() {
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
