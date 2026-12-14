//! 1345 ResampleButton: generated from compose; renders and answers its checks.

use ely_nsh_audio::{resample_button};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(resample_button().sources(vec!["Synth".into()]).rates(vec!["44.1 kHz".into(), "48 kHz".into()]).on_resample(move |e: &ely_nsh_audio::ResampleButtonEvent| { let ely_nsh_audio::ResampleButtonEvent::Resample(s, r) = e; said.set(format!("resample {s} {r}").into()) }))))
}

#[test]
fn resample_button_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:48 KHZ").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:RESAMPLE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resample 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:resample 0 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RS_CHECKED".into(), "QV0S0 {item}".into()), ("RS_GO".into(), "QV1S0".into()), ("RS_PERCENT".into(), "QV2S0 {value}".into()), ("RS_PICK".into(), "QV3S0".into()), ("RS_PROGRESS".into(), "QV4S0".into()), ("RS_RATE".into(), "QV5S0".into()), ("RS_SOURCE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(resample_button().sources(vec!["Synth".into()]).rates(vec!["44.1 kHz".into(), "48 kHz".into()]).on_resample(move |e: &ely_nsh_audio::ResampleButtonEvent| { let ely_nsh_audio::ResampleButtonEvent::Resample(s, r) = e; said.set(format!("resample {s} {r}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(resample_button().sources(vec!["Synth".into()]).rates(vec!["44.1 kHz".into(), "48 kHz".into()]).on_resample(move |e: &ely_nsh_audio::ResampleButtonEvent| { let ely_nsh_audio::ResampleButtonEvent::Resample(s, r) = e; said.set(format!("resample {s} {r}").into()) }))))
}

#[test]
fn resample_button_overrides_copy() {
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
