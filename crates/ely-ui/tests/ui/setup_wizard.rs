//! 1060 SetupWizard: generated from compose; renders and answers its checks.

use ely_nsh_saas::{setup_wizard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(setup_wizard().roles(vec!["Engineer".into()]).integrations(vec!["Slack".into()]))))
}

#[test]
fn setup_wizard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:WORKSPACE NAME").unwrap(), "missing {}; on screen: {:?}", "text:WORKSPACE NAME", app.screen().texts());
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:INVITE TEAMMATES").unwrap(), "missing {}; on screen: {:?}", "text:INVITE TEAMMATES", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SW_ADD".into(), "QV0S0".into()), ("SW_BACK".into(), "QV1S0".into()), ("SW_EMAILS".into(), "QV2S0".into()), ("SW_FINISH".into(), "QV3S0".into()), ("SW_INVITE".into(), "QV4S0".into()), ("SW_NAME".into(), "QV5S0".into()), ("SW_NEXT".into(), "QV6S0".into()), ("SW_PICK".into(), "QV7S0".into()), ("SW_REMOVE".into(), "QV8S0 {tag}".into()), ("SW_ROLE".into(), "QV9S0".into()), ("SW_STEP".into(), "QV10S0 {n} {total} {name}".into()), ("SW_STEPS".into(), "QV11S0 | QV11S1 | QV11S2 | QV11S3".into()), ("SW_SUMMARY".into(), "QV12S0".into()), ("SW_TERMS".into(), "QV13S0 | QV13S1 | QV13S2 | QV13S3".into()), ("SW_TOOLS".into(), "QV14S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(setup_wizard().roles(vec!["Engineer".into()]).integrations(vec!["Slack".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(setup_wizard().roles(vec!["Engineer".into()]).integrations(vec!["Slack".into()]))))
}

#[test]
fn setup_wizard_overrides_copy() {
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
