//! 1269 AiCompletionGhost: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{ai_completion_ghost};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(ai_completion_ghost().before("fn add(a: i32, b: i32) -> i32 {").suggestions(vec!["a + b }".into(), "b + a }".into()]).on_accept(move |i: &u32| said.set(format!("take {i}").into())))))
}

#[test]
fn ai_completion_ghost_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:a + b }").unwrap(), "missing {}; on screen: {:?}", "text:a + b }", app.screen().texts());
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:b + a }").unwrap(), "missing {}; on screen: {:?}", "text:b + a }", app.screen().texts());
    app.press("text:ACCEPT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:take 1").unwrap(), "missing {}; on screen: {:?}", "text:said:take 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AI_ACTIONS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("AI_LABEL".into(), "QV1S0".into()), ("AI_WHICH".into(), "QV2S0 {n} {total}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(ai_completion_ghost().before("fn add(a: i32, b: i32) -> i32 {").suggestions(vec!["a + b }".into(), "b + a }".into()]).on_accept(move |i: &u32| said.set(format!("take {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(ai_completion_ghost().before("fn add(a: i32, b: i32) -> i32 {").suggestions(vec!["a + b }".into(), "b + a }".into()]).on_accept(move |i: &u32| said.set(format!("take {i}").into())))))
}

#[test]
fn ai_completion_ghost_overrides_copy() {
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
