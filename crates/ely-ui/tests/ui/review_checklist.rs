//! 1169 ReviewChecklist: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{review_checklist};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(review_checklist().items(vec!["Tests pass".into()]).hints(vec!["CI is green".into()]).on_approve(move |n: &String| said.set(format!("ok {}", n.len()).into())))))
}

#[test]
fn review_checklist_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Tests pass").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:APPROVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ok 0").unwrap(), "missing {}; on screen: {:?}", "text:said:ok 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RL_APPROVE".into(), "QV0S0".into()), ("RL_CHANGES".into(), "QV1S0".into()), ("RL_DONE".into(), "QV2S0".into()), ("RL_FORMAT".into(), "QV3S0 {value}".into()), ("RL_LABEL".into(), "QV4S0".into()), ("RL_NOTE".into(), "QV5S0".into()), ("RL_NOTE_HINT".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(review_checklist().items(vec!["Tests pass".into()]).hints(vec!["CI is green".into()]).on_approve(move |n: &String| said.set(format!("ok {}", n.len()).into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(review_checklist().items(vec!["Tests pass".into()]).hints(vec!["CI is green".into()]).on_approve(move |n: &String| said.set(format!("ok {}", n.len()).into())))))
}

#[test]
fn review_checklist_overrides_copy() {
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
