//! 1102 PricingTable: generated from compose; renders and answers its checks.

use ely_nsh_saas::{pricing_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(pricing_table().plans(vec!["Team".into(), "Business".into()]).monthly(vec![12.0, 30.0]).yearly(vec![10.0, 25.0]).currency("USD").on_choose(move |e: &ely_nsh_saas::PricingTableEvent| { let ely_nsh_saas::PricingTableEvent::Choose(p, c) = e; said.set(format!("choose {p} {c}").into()) }))))
}

#[test]
fn pricing_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:YEARLY").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CHOOSE PLAN >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:choose 1 1").unwrap(), "missing {}; on screen: {:?}", "text:said:choose 1 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PR_BEST".into(), "QV0S0".into()), ("PR_CHOOSE".into(), "QV1S0".into()), ("PR_CYCLE".into(), "QV2S0".into()), ("PR_CYCLES".into(), "QV3S0 | QV3S1".into()), ("PR_FEATURES".into(), "QV4S0".into()), ("PR_PRICE".into(), "QV5S0 {price} {currency}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(pricing_table().plans(vec!["Team".into(), "Business".into()]).monthly(vec![12.0, 30.0]).yearly(vec![10.0, 25.0]).currency("USD").on_choose(move |e: &ely_nsh_saas::PricingTableEvent| { let ely_nsh_saas::PricingTableEvent::Choose(p, c) = e; said.set(format!("choose {p} {c}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(pricing_table().plans(vec!["Team".into(), "Business".into()]).monthly(vec![12.0, 30.0]).yearly(vec![10.0, 25.0]).currency("USD").on_choose(move |e: &ely_nsh_saas::PricingTableEvent| { let ely_nsh_saas::PricingTableEvent::Choose(p, c) = e; said.set(format!("choose {p} {c}").into()) }))))
}

#[test]
fn pricing_table_overrides_copy() {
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
