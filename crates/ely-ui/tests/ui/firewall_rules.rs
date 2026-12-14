//! 1251 FirewallRules: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{firewall_rules};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(firewall_rules().directions(vec![0, 1]).ports(vec!["443".into(), "53".into()]).sources(vec!["0.0.0.0/0".into(), "192.168.0.0/16".into()]).actions(vec![0, 1]).on_add(move |e: &ely_nsh_devtools::FirewallRulesEvent| { if let ely_nsh_devtools::FirewallRulesEvent::Add(w, p, s, a) = e { said.set(format!("add {w} {} {} {a}", p.len(), s.len()).into()) } }))))
}

#[test]
fn firewall_rules_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.screen().matches("text:192.168.0.0/16").unwrap(), "still shows {}; on screen: {:?}", "text:192.168.0.0/16", app.screen().texts());
    app.press("text:OUTBOUND").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:192.168.0.0/16").unwrap(), "missing {}; on screen: {:?}", "text:192.168.0.0/16", app.screen().texts());
    app.press("text:ADD RULE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add 1 0 0 0").unwrap(), "missing {}; on screen: {:?}", "text:said:add 1 0 0 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FW_ACTION".into(), "QV0S0".into()), ("FW_ADD".into(), "QV1S0".into()), ("FW_COLUMNS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("FW_EMPTY".into(), "QV3S0".into()), ("FW_LABEL".into(), "QV4S0".into()), ("FW_PORT".into(), "QV5S0".into()), ("FW_PORT_HINT".into(), "QV6S0".into()), ("FW_SORT".into(), "QV7S0 {column}".into()), ("FW_SOURCE".into(), "QV8S0".into()), ("FW_SOURCE_HINT".into(), "QV9S0".into()), ("FW_VERDICTS".into(), "QV10S0 | QV10S1".into()), ("FW_WAY".into(), "QV11S0".into()), ("FW_WAYS".into(), "QV12S0 | QV12S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(firewall_rules().directions(vec![0, 1]).ports(vec!["443".into(), "53".into()]).sources(vec!["0.0.0.0/0".into(), "192.168.0.0/16".into()]).actions(vec![0, 1]).on_add(move |e: &ely_nsh_devtools::FirewallRulesEvent| { if let ely_nsh_devtools::FirewallRulesEvent::Add(w, p, s, a) = e { said.set(format!("add {w} {} {} {a}", p.len(), s.len()).into()) } }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(firewall_rules().directions(vec![0, 1]).ports(vec!["443".into(), "53".into()]).sources(vec!["0.0.0.0/0".into(), "192.168.0.0/16".into()]).actions(vec![0, 1]).on_add(move |e: &ely_nsh_devtools::FirewallRulesEvent| { if let ely_nsh_devtools::FirewallRulesEvent::Add(w, p, s, a) = e { said.set(format!("add {w} {} {} {a}", p.len(), s.len()).into()) } }))))
}

#[test]
fn firewall_rules_overrides_copy() {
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
