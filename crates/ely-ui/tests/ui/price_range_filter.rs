//! 0612 PriceRangeFilter: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{price_range_filter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(price_range_filter().min(0.0).max(500.0).value(vec![40.0, 300.0]).spread(vec![4.0, 9.0, 3.0]).currency("USD")))
}

#[test]
fn price_range_filter_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PRICE BOUNDS").unwrap(), "missing {}; on screen: {:?}", "text:PRICE BOUNDS", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PR_FORMAT".into(), "QV0S0 {value}".into()), ("PR_HIGH".into(), "QV1S0".into()), ("PR_LOW".into(), "QV2S0".into()), ("PR_RANGE".into(), "QV3S0".into()), ("PR_SERIES".into(), "QV4S0".into()), ("PR_SPREAD".into(), "QV5S0".into()), ("PR_THUMBS".into(), "QV6S0 | QV6S1".into()), ("PR_TITLE".into(), "QV7S0".into()), ("PR_UNIT".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(price_range_filter().min(0.0).max(500.0).value(vec![40.0, 300.0]).spread(vec![4.0, 9.0, 3.0]).currency("USD")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(price_range_filter().min(0.0).max(500.0).value(vec![40.0, 300.0]).spread(vec![4.0, 9.0, 3.0]).currency("USD")))
}

#[test]
fn price_range_filter_overrides_copy() {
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
