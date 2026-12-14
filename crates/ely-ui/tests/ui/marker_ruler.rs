//! 1278 MarkerRuler: generated from compose; renders and answers its checks.

use ely_nsh_audio::{marker_ruler};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(marker_ruler().names(vec!["Intro".into(), "Drop".into()]).times(vec![0.0, 32.0]).duration(120.0).on_jump(move |i: &u32| said.set(format!("jump {i}").into())))))
}

#[test]
fn marker_ruler_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DROP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:jump 1").unwrap(), "missing {}; on screen: {:?}", "text:said:jump 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MR_ADD".into(), "QV0S0".into()), ("MR_EMPTY".into(), "QV1S0".into()), ("MR_LIST".into(), "QV2S0".into()), ("MR_LOADED".into(), "QV3S0".into()), ("MR_RULER".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(marker_ruler().names(vec!["Intro".into(), "Drop".into()]).times(vec![0.0, 32.0]).duration(120.0).on_jump(move |i: &u32| said.set(format!("jump {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(marker_ruler().names(vec!["Intro".into(), "Drop".into()]).times(vec![0.0, 32.0]).duration(120.0).on_jump(move |i: &u32| said.set(format!("jump {i}").into())))))
}

#[test]
fn marker_ruler_overrides_copy() {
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
