//! 2173 DialogueTreeEditor: generated from compose; renders and answers its checks.

use ely_nsh_game::{dialogue_tree_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(dialogue_tree_editor().conversation("Gate").nodes(12).dead(2).on_check(move || said.set("check".into())))))
}

#[test]
fn dialogue_tree_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:VALIDATE GRAPH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:check").unwrap(), "missing {}; on screen: {:?}", "text:said:check", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DT_BOARD".into(), "QV0S0".into()), ("DT_CHECK".into(), "QV1S0".into()), ("DT_CLEAN".into(), "QV2S0".into()), ("DT_DEAD".into(), "QV3S0 {n}".into()), ("DT_KINDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("DT_NODES".into(), "QV5S0 {n}".into()), ("DT_PORTS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into()), ("DT_WORDS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(dialogue_tree_editor().conversation("Gate").nodes(12).dead(2).on_check(move || said.set("check".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(dialogue_tree_editor().conversation("Gate").nodes(12).dead(2).on_check(move || said.set("check".into())))))
}

#[test]
fn dialogue_tree_editor_overrides_copy() {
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
