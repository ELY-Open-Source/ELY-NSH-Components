//! 1299 AuxReturn: generated from compose; renders and answers its checks.

use ely_nsh_audio::{aux_return};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(aux_return().name("Hall").effects(vec!["Plate".into(), "Hall".into()]).level(0.5).pan(0.5).on_mute(move |v: &bool| said.set(format!("mute {v}").into())))))
}

#[test]
fn aux_return_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MUTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mute true").unwrap(), "missing {}; on screen: {:?}", "text:said:mute true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AX_CHECKED".into(), "QV0S0 {item}".into()), ("AX_EFFECT".into(), "QV1S0".into()), ("AX_META".into(), "QV2S0".into()), ("AX_MUTE".into(), "QV3S0".into()), ("AX_PICK".into(), "QV4S0".into()), ("AX_RINGS".into(), "QV5S0 | QV5S1 | QV5S2 {outer} {inner}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(aux_return().name("Hall").effects(vec!["Plate".into(), "Hall".into()]).level(0.5).pan(0.5).on_mute(move |v: &bool| said.set(format!("mute {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(aux_return().name("Hall").effects(vec!["Plate".into(), "Hall".into()]).level(0.5).pan(0.5).on_mute(move |v: &bool| said.set(format!("mute {v}").into())))))
}

#[test]
fn aux_return_overrides_copy() {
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
