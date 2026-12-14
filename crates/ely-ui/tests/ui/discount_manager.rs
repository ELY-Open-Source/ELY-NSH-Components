//! 0696 DiscountManager: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{DiscountManagerEvent, discount_manager};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(discount_manager().codes(vec!["SPRING10".into()]).uses(vec![12]).limits(vec![100]).active(vec![0]).on_toggle(move |e: &DiscountManagerEvent| if let DiscountManagerEvent::Toggle(i, v) = e { said.set(format!("code {i} {v}").into()) })))
}

#[test]
fn discount_manager_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SPRING10").unwrap(), "missing {}; on screen: {:?}", "text:SPRING10", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DM_FORMAT".into(), "QV0S0 {value}".into()), ("DM_NEW".into(), "QV1S0".into()), ("DM_OFF".into(), "QV2S0".into()), ("DM_ON".into(), "QV3S0".into()), ("DM_SWITCH".into(), "QV4S0 {code}".into()), ("DM_TITLE".into(), "QV5S0".into()), ("DM_USED".into(), "QV6S0 {n} {max}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(discount_manager().codes(vec!["SPRING10".into()]).uses(vec![12]).limits(vec![100]).active(vec![0]).on_toggle(move |e: &DiscountManagerEvent| if let DiscountManagerEvent::Toggle(i, v) = e { said.set(format!("code {i} {v}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(discount_manager().codes(vec!["SPRING10".into()]).uses(vec![12]).limits(vec![100]).active(vec![0]).on_toggle(move |e: &DiscountManagerEvent| if let DiscountManagerEvent::Toggle(i, v) = e { said.set(format!("code {i} {v}").into()) })))
}

#[test]
fn discount_manager_overrides_copy() {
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
