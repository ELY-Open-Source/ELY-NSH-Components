//! 2102 DifficultySelect: generated from compose; renders and answers its checks.

use ely_nsh_game::{difficulty_select};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(difficulty_select().value(1).on_confirm(move |i: &u32| said.set(format!("start {i}").into())))))
}

#[test]
fn difficulty_select_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BEGIN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:start 1").unwrap(), "missing {}; on screen: {:?}", "text:said:start 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DS_CHALLENGE".into(), "QV0S0".into()), ("DS_HINTS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("DS_LEVELS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("DS_OF".into(), "QV3S0 {n} {total}".into()), ("DS_START".into(), "QV4S0".into()), ("DS_STEP".into(), "QV5S0 {n} {total}".into()), ("DS_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(difficulty_select().value(1).on_confirm(move |i: &u32| said.set(format!("start {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(difficulty_select().value(1).on_confirm(move |i: &u32| said.set(format!("start {i}").into())))))
}

#[test]
fn difficulty_select_overrides_copy() {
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
