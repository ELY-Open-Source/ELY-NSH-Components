//! 2259 YieldChart: generated from compose; renders and answers its checks.

use ely_nsh_industry::{yield_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(yield_chart().ticks(vec!["W1".into(), "W2".into()]).yields(vec![96.0, 98.5]).target(97.0))))
}

#[test]
fn yield_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/First-pass yield/").unwrap(), "missing {}; on screen: {:?}", "label:/First-pass yield/", app.screen().texts());
    assert!(app.screen().matches("text:/1/").unwrap(), "missing {}; on screen: {:?}", "text:/1/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("YC_LATEST".into(), "QV0S0".into()), ("YC_PERCENT".into(), "QV1S0".into()), ("YC_SERIES".into(), "QV2S0 | QV2S1".into()), ("YC_SHORT".into(), "QV3S0 {n}".into()), ("YC_TITLE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(yield_chart().ticks(vec!["W1".into(), "W2".into()]).yields(vec![96.0, 98.5]).target(97.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(yield_chart().ticks(vec!["W1".into(), "W2".into()]).yields(vec![96.0, 98.5]).target(97.0))))
}

#[test]
fn yield_chart_overrides_copy() {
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
