//! 2174 QuestFlowEditor: generated from compose; renders and answers its checks.

use ely_nsh_game::{quest_flow_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(quest_flow_editor().stages(vec!["Find".into(), "Return".into()]).on_test(move || said.set("test".into())))))
}

#[test]
fn quest_flow_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TEST QUEST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:test").unwrap(), "missing {}; on screen: {:?}", "text:said:test", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("QF_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("QF_EDIT".into(), "QV1S0 {cell}".into()), ("QF_EDITING".into(), "QV2S0".into()), ("QF_INVALID".into(), "QV3S0".into()), ("QF_OBJECTIVES".into(), "QV4S0".into()), ("QF_STAGE".into(), "QV5S0 {n}".into()), ("QF_STAGES".into(), "QV6S0".into()), ("QF_TEST".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(quest_flow_editor().stages(vec!["Find".into(), "Return".into()]).on_test(move || said.set("test".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(quest_flow_editor().stages(vec!["Find".into(), "Return".into()]).on_test(move || said.set("test".into())))))
}

#[test]
fn quest_flow_editor_overrides_copy() {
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
