//! 0562 CollateralForm: generated from compose; renders and answers its checks.

use ely_nsh_banking::{collateral_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(collateral_form()))
}

#[test]
fn collateral_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Select asset type, description, and estimated value.").unwrap(), "missing {}; on screen: {:?}", "text:Select asset type, description, and estimated value.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CO_ABOUT".into(), "QV0S0".into()), ("CO_ABOUT_HINT".into(), "QV1S0".into()), ("CO_KIND".into(), "QV2S0".into()), ("CO_KINDS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("CO_KIND_PICK".into(), "QV4S0".into()), ("CO_MISSING".into(), "QV5S0".into()), ("CO_PHOTO".into(), "QV6S0".into()), ("CO_PHOTO_WORDS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3 | QV7S4 | QV7S5".into()), ("CO_SAVE".into(), "QV8S0".into()), ("CO_TITLE".into(), "QV9S0".into()), ("CO_WORTH".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(collateral_form()))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(collateral_form()))
}

#[test]
fn collateral_form_overrides_copy() {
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
