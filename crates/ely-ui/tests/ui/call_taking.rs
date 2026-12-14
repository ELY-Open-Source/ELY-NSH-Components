//! 2491 CallTaking: generated from compose; renders and answers its checks.

use ely_nsh_gov::{call_taking};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(call_taking().types(vec!["Theft".into()]))))
}

#[test]
fn call_taking_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CREATE CALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Enter incident address").unwrap(), "missing {}; on screen: {:?}", "text:Enter incident address", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CK_CREATE".into(), "QV0S0".into()), ("CK_HURT".into(), "QV1S0".into()), ("CK_HURT_HINT".into(), "QV2S0".into()), ("CK_NEED_PLACE".into(), "QV3S0".into()), ("CK_NEED_TYPE".into(), "QV4S0".into()), ("CK_NOTES".into(), "QV5S0".into()), ("CK_NOTES_HINT".into(), "QV6S0".into()), ("CK_NO_TYPE".into(), "QV7S0".into()), ("CK_PHONE".into(), "QV8S0".into()), ("CK_PLACE".into(), "QV9S0".into()), ("CK_PLACE_HINT".into(), "QV10S0".into()), ("CK_PRIORITIES".into(), "QV11S0 | QV11S1 | QV11S2".into()), ("CK_PRIORITY".into(), "QV12S0".into()), ("CK_TITLE".into(), "QV13S0".into()), ("CK_TYPE".into(), "QV14S0".into()), ("CK_TYPE_HINT".into(), "QV15S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(call_taking().types(vec!["Theft".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(call_taking().types(vec!["Theft".into()]))))
}

#[test]
fn call_taking_overrides_copy() {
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
