//! 1155 ChurnRiskList: generated from compose; renders and answers its checks.

use ely_nsh_saas::{churn_risk_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(churn_risk_list().accounts(vec!["Acme".into(), "Nord".into(), "Vik".into()]).revenue(vec![100.0, 200.0, 50.0]).risk(vec![60.0, 90.0, 10.0]).currency("USD").on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn churn_risk_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.screen().matches("text:Vik").unwrap(), "still shows {}; on screen: {:?}", "text:Vik", app.screen().texts());
    app.press("text:Nord").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CK_AT_RISK".into(), "QV0S0".into()), ("CK_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("CK_EMPTY".into(), "QV2S0".into()), ("CK_FLOOR".into(), "QV3S0".into()), ("CK_FORMAT".into(), "QV4S0 {value}".into()), ("CK_LABEL".into(), "QV5S0".into()), ("CK_SORT".into(), "QV6S0 {column}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(churn_risk_list().accounts(vec!["Acme".into(), "Nord".into(), "Vik".into()]).revenue(vec![100.0, 200.0, 50.0]).risk(vec![60.0, 90.0, 10.0]).currency("USD").on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(churn_risk_list().accounts(vec!["Acme".into(), "Nord".into(), "Vik".into()]).revenue(vec![100.0, 200.0, 50.0]).risk(vec![60.0, 90.0, 10.0]).currency("USD").on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn churn_risk_list_overrides_copy() {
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
