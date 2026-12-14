//! 2626 GuardrailRules: generated from compose; renders and answers its checks.

use ely_nsh_ai::{guardrail_rules};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(guardrail_rules().rules(vec!["No medical advice".into()]).notes(vec!["".into()]).on_action(move |i: &u32| said.set(format!("action {i}").into())))))
}

#[test]
fn guardrail_rules_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/No medical advice/i").unwrap(), "missing {}; on screen: {:?}", "text:/No medical advice/i", app.screen().texts());
    app.press("text:WARN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:action 1").unwrap(), "missing {}; on screen: {:?}", "text:said:action 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GR_ACTION".into(), "QV0S0".into()), ("GR_ACTIONS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("GR_ADD".into(), "QV2S0".into()), ("GR_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(guardrail_rules().rules(vec!["No medical advice".into()]).notes(vec!["".into()]).on_action(move |i: &u32| said.set(format!("action {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(guardrail_rules().rules(vec!["No medical advice".into()]).notes(vec!["".into()]).on_action(move |i: &u32| said.set(format!("action {i}").into())))))
}

#[test]
fn guardrail_rules_overrides_copy() {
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
