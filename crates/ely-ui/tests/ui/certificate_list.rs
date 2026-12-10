//! 1244 CertificateList: generated from compose; renders and answers its checks.

use ely_devtools::{certificate_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(certificate_list().domains(vec!["acme.dev".into(), "shop.acme.dev".into()]).issuers(vec!["LE".into(), "LE".into()]).expiries(vec!["1 Mar".into(), "20 Dec".into()]).days(vec![80, 10]).on_renew(move |i: &u32| said.set(format!("renew {i}").into())))))
}

#[test]
fn certificate_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RENEW NOW >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:renew 1").unwrap(), "missing {}; on screen: {:?}", "text:said:renew 1", app.screen().texts());
}
