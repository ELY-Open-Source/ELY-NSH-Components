//! 2166 LevelEditorCanvas: generated from compose; renders and answers its checks.

use ely_nsh_game::{level_editor_canvas};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(level_editor_canvas().layers(vec!["Ground".into(), "Props".into()]).on_snap(move |i: &u32| said.set(format!("snap {i}").into())))))
}

#[test]
fn level_editor_canvas_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:16 PX").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:snap 2").unwrap(), "missing {}; on screen: {:?}", "text:said:snap 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LE_BOARD".into(), "QV0S0".into()), ("LE_CHECKED".into(), "QV1S0 {item}".into()), ("LE_LAYER".into(), "QV2S0".into()), ("LE_SNAP".into(), "QV3S0".into()), ("LE_SNAPS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("LE_TOOLS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 | QV5S5 | QV5S6".into()), ("LE_TOOL_NAMES".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6".into()), ("LE_WORDS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(level_editor_canvas().layers(vec!["Ground".into(), "Props".into()]).on_snap(move |i: &u32| said.set(format!("snap {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(level_editor_canvas().layers(vec!["Ground".into(), "Props".into()]).on_snap(move |i: &u32| said.set(format!("snap {i}").into())))))
}

#[test]
fn level_editor_canvas_overrides_copy() {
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
