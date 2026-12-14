//! 1133 CustomFieldsEditor: generated from compose; renders and answers its checks.

use ely_nsh_saas::{custom_fields_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(custom_fields_editor().names(vec!["Region".into()]).kinds(vec![1]).helps(vec!["Sales area".into()]).types(vec!["Text".into(), "Choice".into()]))))
}

#[test]
fn custom_fields_editor_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:REGION").unwrap(), "missing {}; on screen: {:?}", "text:REGION", app.screen().texts());
    assert!(app.screen().matches("text:Choice").unwrap(), "missing {}; on screen: {:?}", "text:Choice", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CF_ADD".into(), "QV0S0".into()), ("CF_CHECKED".into(), "QV1S0 {item}".into()), ("CF_COLUMNS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("CF_EDIT".into(), "QV3S0 {cell}".into()), ("CF_INVALID".into(), "QV4S0".into()), ("CF_LABEL".into(), "QV5S0".into()), ("CF_NAME".into(), "QV6S0".into()), ("CF_NAME_HINT".into(), "QV7S0".into()), ("CF_TYPE".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(custom_fields_editor().names(vec!["Region".into()]).kinds(vec![1]).helps(vec!["Sales area".into()]).types(vec!["Text".into(), "Choice".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(custom_fields_editor().names(vec!["Region".into()]).kinds(vec![1]).helps(vec!["Sales area".into()]).types(vec!["Text".into(), "Choice".into()]))))
}

#[test]
fn custom_fields_editor_overrides_copy() {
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
