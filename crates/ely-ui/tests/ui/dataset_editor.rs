//! 2597 DatasetEditor: generated from compose; renders and answers its checks.

use ely_nsh_ai::{dataset_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(dataset_editor().rows(vec![vec!["1".into(), "Hi".into(), "Hello!".into(), "train".into()]]).on_add(move || said.set("add".into())))))
}

#[test]
fn dataset_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Hello!").unwrap(), "missing {}; on screen: {:?}", "text:Hello!", app.screen().texts());
    app.press("text:ADD ROW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add").unwrap(), "missing {}; on screen: {:?}", "text:said:add", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DE_ADD".into(), "QV0S0".into()), ("DE_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("DE_COUNT".into(), "QV2S0 {n}".into()), ("DE_EDIT".into(), "QV3S0 {cell}".into()), ("DE_INVALID".into(), "QV4S0".into()), ("DE_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(dataset_editor().rows(vec![vec!["1".into(), "Hi".into(), "Hello!".into(), "train".into()]]).on_add(move || said.set("add".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(dataset_editor().rows(vec![vec!["1".into(), "Hi".into(), "Hello!".into(), "train".into()]]).on_add(move || said.set("add".into())))))
}

#[test]
fn dataset_editor_overrides_copy() {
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
