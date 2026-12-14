//! 2101 AccessibilityGame: generated from compose; renders and answers its checks.

use ely_nsh_game::{accessibility_game};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(accessibility_game().on_filter(move |i: &u32| said.set(format!("filter {i}").into())))))
}

#[test]
fn accessibility_game_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PROTANOPIA").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:filter 1").unwrap(), "missing {}; on screen: {:?}", "text:said:filter 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AG_ASSIST".into(), "QV0S0".into()), ("AG_FILTER".into(), "QV1S0".into()), ("AG_FILTERS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("AG_HELPS".into(), "QV3S0".into()), ("AG_HELP_HINTS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("AG_HELP_NAMES".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("AG_PERCENT".into(), "QV6S0 {value}".into()), ("AG_SPEED".into(), "QV7S0".into()), ("AG_TITLE".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(accessibility_game().on_filter(move |i: &u32| said.set(format!("filter {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(accessibility_game().on_filter(move |i: &u32| said.set(format!("filter {i}").into())))))
}

#[test]
fn accessibility_game_overrides_copy() {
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
