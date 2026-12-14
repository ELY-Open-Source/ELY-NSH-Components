//! 2545 BranchConversation: generated from compose; renders and answers its checks.

use ely_nsh_ai::{branch_conversation};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(branch_conversation().prompt("Shorter please").branches(vec!["Take the 9:10.".into(), "Fly at noon.".into()]).value(1).author("Agent").on_fork(move || said.set("fork".into())))))
}

#[test]
fn branch_conversation_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Fly at noon.").unwrap(), "missing {}; on screen: {:?}", "text:Fly at noon.", app.screen().texts());
    app.press("text:FORK BRANCH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:fork").unwrap(), "missing {}; on screen: {:?}", "text:said:fork", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BC_BRANCH".into(), "QV0S0 {n} {total}".into()), ("BC_BRANCHES".into(), "QV1S0".into()), ("BC_FORK".into(), "QV2S0".into()), ("BC_OF".into(), "QV3S0 {n} {total}".into()), ("BC_YOU".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(branch_conversation().prompt("Shorter please").branches(vec!["Take the 9:10.".into(), "Fly at noon.".into()]).value(1).author("Agent").on_fork(move || said.set("fork".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(branch_conversation().prompt("Shorter please").branches(vec!["Take the 9:10.".into(), "Fly at noon.".into()]).value(1).author("Agent").on_fork(move || said.set("fork".into())))))
}

#[test]
fn branch_conversation_overrides_copy() {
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
