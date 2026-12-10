//! 1243 DnsRecordTable: generated from compose; renders and answers its checks.

use ely_devtools::{dns_record_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(dns_record_table().zone("acme.dev").names(vec!["www".into()]).kinds(vec!["CNAME".into()]).values(vec!["acme.dev.".into()]).ttls(vec![300]).on_add(move |e: &ely_devtools::DnsRecordTableEvent| { if let ely_devtools::DnsRecordTableEvent::Add(k, n, v) = e { said.set(format!("add {k} {} {}", n.len(), v.len()).into()) } }))))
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
