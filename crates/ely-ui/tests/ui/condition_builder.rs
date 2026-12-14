//! 1579 ConditionBuilder: generated from compose; renders and answers its checks.

use ely_nsh_home::{condition_builder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(condition_builder().fields(vec!["Someone is home".into()]))))
}

#[test]
fn condition_builder_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:RULES").unwrap(), "missing {}; on screen: {:?}", "text:RULES", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CB_ADD".into(), "QV0S0".into()), ("CB_JOINS".into(), "QV1S0 | QV1S1".into()), ("CB_META".into(), "QV2S0".into()), ("CB_OPERATORS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("CB_PLACEHOLDER".into(), "QV4S0".into()), ("CB_PREVIEW".into(), "QV5S0".into()), ("CB_REMOVE".into(), "QV6S0 {n}".into()), ("CB_RULES".into(), "QV7S0".into()), ("CB_TITLE".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(condition_builder().fields(vec!["Someone is home".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(condition_builder().fields(vec!["Someone is home".into()]))))
}

#[test]
fn condition_builder_overrides_copy() {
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
