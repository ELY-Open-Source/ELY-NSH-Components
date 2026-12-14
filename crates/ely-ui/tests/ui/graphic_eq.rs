//! 1362 GraphicEq: generated from compose; renders and answers its checks.

use ely_nsh_audio::{graphic_eq};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(graphic_eq().bands(vec!["63".into(), "1K".into()]).gains(vec![0.7, 0.4]).presets(vec!["Rock".into()]).on_flat(move || said.set("flat".into())))))
}

#[test]
fn graphic_eq_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FLATTEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:flat").unwrap(), "missing {}; on screen: {:?}", "text:said:flat", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GE_BANK".into(), "QV0S0".into()), ("GE_CHECKED".into(), "QV1S0 {item}".into()), ("GE_FLAT".into(), "QV2S0".into()), ("GE_PICK".into(), "QV3S0".into()), ("GE_PRESET".into(), "QV4S0".into()), ("GE_WORDS".into(), "QV5S0 | QV5S1 {value}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(graphic_eq().bands(vec!["63".into(), "1K".into()]).gains(vec![0.7, 0.4]).presets(vec!["Rock".into()]).on_flat(move || said.set("flat".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(graphic_eq().bands(vec!["63".into(), "1K".into()]).gains(vec![0.7, 0.4]).presets(vec!["Rock".into()]).on_flat(move || said.set("flat".into())))))
}

#[test]
fn graphic_eq_overrides_copy() {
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
