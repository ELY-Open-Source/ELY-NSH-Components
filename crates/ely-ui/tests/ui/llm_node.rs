//! 2605 LlmNode: generated from compose; renders and answers its checks.

use ely_nsh_ai::{llm_node};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(llm_node().name("Summarize").model("Atlas").prompt("Sum up {{text}}").figures(vec!["1.2K".into(), "180".into(), "1.4 s".into()]).on_edit(move || said.set("edit".into())))))
}

#[test]
fn llm_node_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Sum up {{text}}").unwrap(), "missing {}; on screen: {:?}", "text:Sum up {{text}}", app.screen().texts());
    app.press("text:EDIT NODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:edit").unwrap(), "missing {}; on screen: {:?}", "text:said:edit", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LN_EDIT".into(), "QV0S0".into()), ("LN_LAST".into(), "QV1S0".into()), ("LN_TERMS".into(), "QV2S0 | QV2S1 | QV2S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(llm_node().name("Summarize").model("Atlas").prompt("Sum up {{text}}").figures(vec!["1.2K".into(), "180".into(), "1.4 s".into()]).on_edit(move || said.set("edit".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(llm_node().name("Summarize").model("Atlas").prompt("Sum up {{text}}").figures(vec!["1.2K".into(), "180".into(), "1.4 s".into()]).on_edit(move || said.set("edit".into())))))
}

#[test]
fn llm_node_overrides_copy() {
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
