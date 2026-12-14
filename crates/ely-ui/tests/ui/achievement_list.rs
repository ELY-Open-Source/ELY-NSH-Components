//! 2124 AchievementList: generated from compose; renders and answers its checks.

use ely_nsh_game::{achievement_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(achievement_list().names(vec!["First blood".into(), "Pacifist".into()]).progress(vec![100.0, 20.0]).on_filter(move |i: &u32| said.set(format!("filter {i}").into())))))
}

#[test]
fn achievement_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LOCKED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:filter 2").unwrap(), "missing {}; on screen: {:?}", "text:said:filter 2", app.screen().texts());
    assert!(!app.screen().matches("text:First blood").unwrap(), "still shows {}; on screen: {:?}", "text:First blood", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AL_EARNED".into(), "QV0S0".into()), ("AL_FILTERS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("AL_PERCENT".into(), "QV2S0 {value}".into()), ("AL_RARE".into(), "QV3S0 {n}".into()), ("AL_TITLE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(achievement_list().names(vec!["First blood".into(), "Pacifist".into()]).progress(vec![100.0, 20.0]).on_filter(move |i: &u32| said.set(format!("filter {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(achievement_list().names(vec!["First blood".into(), "Pacifist".into()]).progress(vec![100.0, 20.0]).on_filter(move |i: &u32| said.set(format!("filter {i}").into())))))
}

#[test]
fn achievement_list_overrides_copy() {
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
