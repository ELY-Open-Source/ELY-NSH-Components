//! 0504 SplitBillPanel: generated from compose; renders and answers its checks.

use ely_nsh_banking::{split_bill_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(split_bill_panel().total(90.0).names(vec!["ANA".into(), "BO".into(), "CY".into()]).currency("USD").on_request(move |s: &Vec<f64>| said.set(format!("send {}", s.len()).into())))))
}

#[test]
fn split_bill_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:30.00").unwrap(), "missing {}; on screen: {:?}", "text:30.00", app.screen().texts());
    app.press("text:SEND REQUESTS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send 3").unwrap(), "missing {}; on screen: {:?}", "text:said:send 3", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SB_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("SB_HOW".into(), "QV1S0".into()), ("SB_HOWS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("SB_PERCENT".into(), "QV3S0 {value}".into()), ("SB_SEND".into(), "QV4S0".into()), ("SB_SHARES".into(), "QV5S0".into()), ("SB_TITLE".into(), "QV6S0".into()), ("SB_TOTAL".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(split_bill_panel().total(90.0).names(vec!["ANA".into(), "BO".into(), "CY".into()]).currency("USD").on_request(move |s: &Vec<f64>| said.set(format!("send {}", s.len()).into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(split_bill_panel().total(90.0).names(vec!["ANA".into(), "BO".into(), "CY".into()]).currency("USD").on_request(move |s: &Vec<f64>| said.set(format!("send {}", s.len()).into())))))
}

#[test]
fn split_bill_panel_overrides_copy() {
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
