//! 0690 PriceRuleEditor: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{PriceRuleEditorEvent, price_rule_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(price_rule_editor().fields(vec!["CATEGORY".into()]).percent(15.0).on_save(move |e: &PriceRuleEditorEvent| { let PriceRuleEditorEvent::Save(_, p, o) = e; said.set(format!("rule {p} {o}").into()) })))
}

#[test]
fn price_rule_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE RULE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:rule 15 true").unwrap(), "missing {}; on screen: {:?}", "text:said:rule 15 true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RU_ACTIVE".into(), "QV0S0".into()), ("RU_ADD".into(), "QV1S0".into()), ("RU_CUT".into(), "QV2S0".into()), ("RU_DATES".into(), "QV3S0".into()), ("RU_JOINS".into(), "QV4S0 | QV4S1".into()), ("RU_KEYS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("RU_MONTHS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6 | QV6S7 | QV6S8 | QV6S9 | QV6S10 | QV6S11".into()), ("RU_OFF".into(), "QV7S0".into()), ("RU_ON".into(), "QV8S0".into()), ("RU_OPERATORS".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3 | QV9S4".into()), ("RU_PREVIEW".into(), "QV10S0".into()), ("RU_REMOVE".into(), "QV11S0 {n}".into()), ("RU_SAVE".into(), "QV12S0".into()), ("RU_TITLE".into(), "QV13S0".into()), ("RU_VALUE".into(), "QV14S0".into()), ("RU_WEEKDAYS".into(), "QV15S0 | QV15S1 | QV15S2 | QV15S3 | QV15S4 | QV15S5 | QV15S6".into()), ("RU_WHEN".into(), "QV16S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(price_rule_editor().fields(vec!["CATEGORY".into()]).percent(15.0).on_save(move |e: &PriceRuleEditorEvent| { let PriceRuleEditorEvent::Save(_, p, o) = e; said.set(format!("rule {p} {o}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(price_rule_editor().fields(vec!["CATEGORY".into()]).percent(15.0).on_save(move |e: &PriceRuleEditorEvent| { let PriceRuleEditorEvent::Save(_, p, o) = e; said.set(format!("rule {p} {o}").into()) })))
}

#[test]
fn price_rule_editor_overrides_copy() {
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
