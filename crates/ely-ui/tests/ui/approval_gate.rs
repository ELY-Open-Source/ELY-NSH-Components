//! 1189 ApprovalGate: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{approval_gate};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(approval_gate().facts(vec!["Prod".into(), "v2".into(), "Ada".into()]).approvers(vec!["Lin".into()]).approvals(1).required(2).on_approve(move |n: &String| said.set(format!("yes {}", n.len()).into())))))
}

#[test]
fn approval_gate_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:APPROVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:yes 0").unwrap(), "missing {}; on screen: {:?}", "text:said:yes 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AG_APPROVERS".into(), "QV0S0".into()), ("AG_COUNT".into(), "QV1S0 {n} {total}".into()), ("AG_DECIDE".into(), "QV2S0".into()), ("AG_FORMAT".into(), "QV3S0 {value}".into()), ("AG_KEYS".into(), "QV4S0 | QV4S1".into()), ("AG_MORE".into(), "QV5S0 {n}".into()), ("AG_MORE_SAY".into(), "QV6S0 {n}".into()), ("AG_NOTE".into(), "QV7S0".into()), ("AG_NOTE_HINT".into(), "QV8S0".into()), ("AG_RING".into(), "QV9S0".into()), ("AG_TERMS".into(), "QV10S0 | QV10S1 | QV10S2".into()), ("AG_TITLE".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(approval_gate().facts(vec!["Prod".into(), "v2".into(), "Ada".into()]).approvers(vec!["Lin".into()]).approvals(1).required(2).on_approve(move |n: &String| said.set(format!("yes {}", n.len()).into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(approval_gate().facts(vec!["Prod".into(), "v2".into(), "Ada".into()]).approvers(vec!["Lin".into()]).approvals(1).required(2).on_approve(move |n: &String| said.set(format!("yes {}", n.len()).into())))))
}

#[test]
fn approval_gate_overrides_copy() {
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
