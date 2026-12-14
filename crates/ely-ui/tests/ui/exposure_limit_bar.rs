//! 0439 ExposureLimitBar: generated from compose; renders and answers its checks.

use ely_nsh_finance::{exposure_limit_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exposure_limit_bar().limits(vec!["GROSS".into()]).usage(vec![0.9]).warning(0.8)))
}

#[test]
fn exposure_limit_bar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:GROSS").unwrap(), "missing {}; on screen: {:?}", "label:GROSS", app.screen().texts());
    assert!(app.screen().matches("label:GROSS Near limit").unwrap(), "missing {}; on screen: {:?}", "label:GROSS Near limit", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EL_FORMAT".into(), "QV0S0 {value}".into()), ("EL_OK".into(), "QV1S0".into()), ("EL_TITLE".into(), "QV2S0".into()), ("EL_WARNING".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exposure_limit_bar().limits(vec!["GROSS".into()]).usage(vec![0.9]).warning(0.8)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exposure_limit_bar().limits(vec!["GROSS".into()]).usage(vec![0.9]).warning(0.8)))
}

#[test]
fn exposure_limit_bar_overrides_copy() {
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
