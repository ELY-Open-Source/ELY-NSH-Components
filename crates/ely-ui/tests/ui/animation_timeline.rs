//! 2169 AnimationTimeline: generated from compose; renders and answers its checks.

use ely_nsh_game::{animation_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(animation_timeline().tracks(vec!["Arm".into()]).starts(vec![1]).lengths(vec![12]).playhead(4).on_play(move |v: &bool| said.set(format!("play {v}").into())))))
}

#[test]
fn animation_timeline_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Play").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:play true").unwrap(), "missing {}; on screen: {:?}", "text:said:play true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AT_BAR".into(), "QV0S0 {task} {start} {end}".into()), ("AT_KEYS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4 | QV1S5 | QV1S6 | QV1S7".into()), ("AT_MARKS".into(), "QV2S0 | QV2S1 {n}".into()), ("AT_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(animation_timeline().tracks(vec!["Arm".into()]).starts(vec![1]).lengths(vec![12]).playhead(4).on_play(move |v: &bool| said.set(format!("play {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(animation_timeline().tracks(vec!["Arm".into()]).starts(vec![1]).lengths(vec![12]).playhead(4).on_play(move |v: &bool| said.set(format!("play {v}").into())))))
}

#[test]
fn animation_timeline_overrides_copy() {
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
