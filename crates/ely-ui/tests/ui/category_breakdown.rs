//! 0480 CategoryBreakdown: generated from compose; renders and answers its checks.

use ely_nsh_banking::{category_breakdown};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(category_breakdown().categories(vec!["FOOD".into(), "RENT".into()]).amounts(vec![100.0, 300.0]).currency("USD")))
}

#[test]
fn category_breakdown_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:75%").unwrap(), "missing {}; on screen: {:?}", "text:75%", app.screen().texts());
    assert!(app.screen().matches("text:300.00").unwrap(), "missing {}; on screen: {:?}", "text:300.00", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CB_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("CB_EMPTY".into(), "QV1S0".into()), ("CB_TABLE".into(), "QV2S0".into()), ("CB_TITLE".into(), "QV3S0".into()), ("CB_TOTAL".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(category_breakdown().categories(vec!["FOOD".into(), "RENT".into()]).amounts(vec![100.0, 300.0]).currency("USD")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(category_breakdown().categories(vec!["FOOD".into(), "RENT".into()]).amounts(vec![100.0, 300.0]).currency("USD")))
}

#[test]
fn category_breakdown_overrides_copy() {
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
