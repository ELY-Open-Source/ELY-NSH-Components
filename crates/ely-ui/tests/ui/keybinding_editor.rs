//! 1272 KeybindingEditor: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{keybinding_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(keybinding_editor().commands(vec!["Save".into(), "Find".into()]).keys(vec!["Ctrl+S".into(), "Ctrl+F".into()]).contexts(vec!["editor".into(), "editor".into()]))))
}

#[test]
fn keybinding_editor_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Ctrl+F").unwrap(), "missing {}; on screen: {:?}", "text:Ctrl+F", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("KB_CLEAR".into(), "QV0S0".into()), ("KB_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("KB_EMPTY".into(), "QV2S0".into()), ("KB_FIND".into(), "QV3S0".into()), ("KB_FIND_HINT".into(), "QV4S0".into()), ("KB_LABEL".into(), "QV5S0".into()), ("KB_NEW".into(), "QV6S0".into()), ("KB_NEW_HINT".into(), "QV7S0".into()), ("KB_PICK".into(), "QV8S0".into()), ("KB_SAVE".into(), "QV9S0".into()), ("KB_SORT".into(), "QV10S0 {column}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(keybinding_editor().commands(vec!["Save".into(), "Find".into()]).keys(vec!["Ctrl+S".into(), "Ctrl+F".into()]).contexts(vec!["editor".into(), "editor".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(keybinding_editor().commands(vec!["Save".into(), "Find".into()]).keys(vec!["Ctrl+S".into(), "Ctrl+F".into()]).contexts(vec!["editor".into(), "editor".into()]))))
}

#[test]
fn keybinding_editor_overrides_copy() {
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
