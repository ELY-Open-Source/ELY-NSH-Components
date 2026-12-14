//! 1206 AlertRuleEditor: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{alert_rule_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alert_rule_editor().metrics(vec!["cpu".into()]).channels(vec!["Email".into()]).on_save(move |e: &ely_nsh_devtools::AlertRuleEditorEvent| { let ely_nsh_devtools::AlertRuleEditorEvent::Save(n, ..) = e; said.set(format!("save {n}").into()) }))))
}

#[test]
fn alert_rule_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE RULE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Enter a name for this alert rule.").unwrap(), "missing {}; on screen: {:?}", "text:Enter a name for this alert rule.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AR_LEVELS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("AR_LIMIT".into(), "QV1S0".into()), ("AR_LIMIT_HINT".into(), "QV2S0".into()), ("AR_METRIC".into(), "QV3S0".into()), ("AR_NAME".into(), "QV4S0".into()), ("AR_NAME_HINT".into(), "QV5S0".into()), ("AR_NEED_NAME".into(), "QV6S0".into()), ("AR_NOTIFY".into(), "QV7S0".into()), ("AR_OPS".into(), "QV8S0 | QV8S1 | QV8S2".into()), ("AR_PICK".into(), "QV9S0".into()), ("AR_RESET".into(), "QV10S0".into()), ("AR_SAVE".into(), "QV11S0".into()), ("AR_SEVERITY".into(), "QV12S0".into()), ("AR_TITLE".into(), "QV13S0".into()), ("AR_WHEN".into(), "QV14S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alert_rule_editor().metrics(vec!["cpu".into()]).channels(vec!["Email".into()]).on_save(move |e: &ely_nsh_devtools::AlertRuleEditorEvent| { let ely_nsh_devtools::AlertRuleEditorEvent::Save(n, ..) = e; said.set(format!("save {n}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alert_rule_editor().metrics(vec!["cpu".into()]).channels(vec!["Email".into()]).on_save(move |e: &ely_nsh_devtools::AlertRuleEditorEvent| { let ely_nsh_devtools::AlertRuleEditorEvent::Save(n, ..) = e; said.set(format!("save {n}").into()) }))))
}

#[test]
fn alert_rule_editor_overrides_copy() {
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
