//! 1251 FirewallRules: generated from compose; renders and answers its checks.

use ely_devtools::{firewall_rules};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(firewall_rules().directions(vec![0, 1]).ports(vec!["443".into(), "53".into()]).sources(vec!["0.0.0.0/0".into(), "192.168.0.0/16".into()]).actions(vec![0, 1]).on_add(move |e: &ely_devtools::FirewallRulesEvent| { if let ely_devtools::FirewallRulesEvent::Add(w, p, s, a) = e { said.set(format!("add {w} {} {} {a}", p.len(), s.len()).into()) } }))))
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
