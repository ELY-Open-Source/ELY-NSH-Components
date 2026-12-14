//! 1119 AddOnsList: generated from compose; renders and answers its checks.

use ely_nsh_saas::{add_ons_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(add_ons_list().names(vec!["Audit log".into(), "Extra storage".into()]).prices(vec![20.0, 15.0]).active(vec![0]).currency("USD").on_apply(move |v: &Vec<u32>| said.set(format!("on {v:?}").into())))))
}

#[test]
fn add_ons_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:20 USD").unwrap(), "missing {}; on screen: {:?}", "text:20 USD", app.screen().texts());
    app.press("label:Extra storage").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:35 USD").unwrap(), "missing {}; on screen: {:?}", "text:35 USD", app.screen().texts());
    app.press("text:UPDATE ADD-ONS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:on [0, 1]").unwrap(), "missing {}; on screen: {:?}", "text:said:on [0, 1]", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AO_APPLY".into(), "QV0S0".into()), ("AO_DOWN".into(), "QV1S0 {delta}".into()), ("AO_LABEL".into(), "QV2S0".into()), ("AO_MONTHLY".into(), "QV3S0".into()), ("AO_PRICE".into(), "QV4S0 {price} {currency}".into()), ("AO_TOTAL".into(), "QV5S0".into()), ("AO_UP".into(), "QV6S0 {delta}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(add_ons_list().names(vec!["Audit log".into(), "Extra storage".into()]).prices(vec![20.0, 15.0]).active(vec![0]).currency("USD").on_apply(move |v: &Vec<u32>| said.set(format!("on {v:?}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(add_ons_list().names(vec!["Audit log".into(), "Extra storage".into()]).prices(vec![20.0, 15.0]).active(vec![0]).currency("USD").on_apply(move |v: &Vec<u32>| said.set(format!("on {v:?}").into())))))
}

#[test]
fn add_ons_list_overrides_copy() {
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
