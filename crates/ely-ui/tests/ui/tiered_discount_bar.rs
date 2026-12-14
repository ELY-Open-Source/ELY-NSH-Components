//! 0680 TieredDiscountBar: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{tiered_discount_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tiered_discount_bar().subtotal(120.0).thresholds(vec![50.0, 100.0]).rewards(vec!["$5 OFF".into(), "$15 OFF".into()]).currency("USD")))
}

#[test]
fn tiered_discount_bar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Maximum savings tier unlocked.").unwrap(), "missing {}; on screen: {:?}", "text:Maximum savings tier unlocked.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TB_AT".into(), "QV0S0 {amount}".into()), ("TB_FORMAT".into(), "QV1S0 {value}".into()), ("TB_LABEL".into(), "QV2S0".into()), ("TB_NEXT".into(), "QV3S0 {amount} {currency} {reward}".into()), ("TB_REACHED".into(), "QV4S0".into()), ("TB_TOP".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tiered_discount_bar().subtotal(120.0).thresholds(vec![50.0, 100.0]).rewards(vec!["$5 OFF".into(), "$15 OFF".into()]).currency("USD")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tiered_discount_bar().subtotal(120.0).thresholds(vec![50.0, 100.0]).rewards(vec!["$5 OFF".into(), "$15 OFF".into()]).currency("USD")))
}

#[test]
fn tiered_discount_bar_overrides_copy() {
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
