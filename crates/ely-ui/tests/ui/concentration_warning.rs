//! 0443 ConcentrationWarning: generated from compose; renders and answers its checks.

use ely_nsh_finance::{concentration_warning};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(concentration_warning().positions(vec!["NVDA".into()]).weights(vec![28.0]).cap(20.0).on_review(move || said.set("review".into()))))
}

#[test]
fn concentration_warning_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Review weights").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:review").unwrap(), "missing {}; on screen: {:?}", "text:said:review", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CW_DISMISS".into(), "QV0S0".into()), ("CW_MESSAGE".into(), "QV1S0 {weight} {cap}".into()), ("CW_REVIEW".into(), "QV2S0".into()), ("CW_TITLE".into(), "QV3S0".into()), ("CW_UNIT".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(concentration_warning().positions(vec!["NVDA".into()]).weights(vec![28.0]).cap(20.0).on_review(move || said.set("review".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(concentration_warning().positions(vec!["NVDA".into()]).weights(vec![28.0]).cap(20.0).on_review(move || said.set("review".into()))))
}

#[test]
fn concentration_warning_overrides_copy() {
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
