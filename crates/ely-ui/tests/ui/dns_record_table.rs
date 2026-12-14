//! 1243 DnsRecordTable: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{dns_record_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(dns_record_table().zone("acme.dev").names(vec!["www".into()]).kinds(vec!["CNAME".into()]).values(vec!["acme.dev.".into()]).ttls(vec![300]).on_add(move |e: &ely_nsh_devtools::DnsRecordTableEvent| { if let ely_nsh_devtools::DnsRecordTableEvent::Add(k, n, v) = e { said.set(format!("add {k} {} {}", n.len(), v.len()).into()) } }))))
}

#[test]
fn dns_record_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:AAAA").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:ADD RECORD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add 1 0 0").unwrap(), "missing {}; on screen: {:?}", "text:said:add 1 0 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DN_ADD".into(), "QV0S0".into()), ("DN_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("DN_EDIT".into(), "QV2S0 {cell}".into()), ("DN_INVALID".into(), "QV3S0".into()), ("DN_KIND".into(), "QV4S0".into()), ("DN_KINDS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("DN_LABEL".into(), "QV6S0".into()), ("DN_NAME".into(), "QV7S0".into()), ("DN_NAME_HINT".into(), "QV8S0".into()), ("DN_VALUE".into(), "QV9S0".into()), ("DN_VALUE_HINT".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(dns_record_table().zone("acme.dev").names(vec!["www".into()]).kinds(vec!["CNAME".into()]).values(vec!["acme.dev.".into()]).ttls(vec![300]).on_add(move |e: &ely_nsh_devtools::DnsRecordTableEvent| { if let ely_nsh_devtools::DnsRecordTableEvent::Add(k, n, v) = e { said.set(format!("add {k} {} {}", n.len(), v.len()).into()) } }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(dns_record_table().zone("acme.dev").names(vec!["www".into()]).kinds(vec!["CNAME".into()]).values(vec!["acme.dev.".into()]).ttls(vec![300]).on_add(move |e: &ely_nsh_devtools::DnsRecordTableEvent| { if let ely_nsh_devtools::DnsRecordTableEvent::Add(k, n, v) = e { said.set(format!("add {k} {} {}", n.len(), v.len()).into()) } }))))
}

#[test]
fn dns_record_table_overrides_copy() {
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
