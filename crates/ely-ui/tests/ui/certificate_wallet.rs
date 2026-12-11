//! 2422 CertificateWallet: generated from compose; renders and answers its checks.

use ely_gov::{certificate_wallet};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(certificate_wallet().titles(vec!["Driving licence".into()]).issuers(vec!["Traffic Police".into()]).expires(vec!["2031-05-01".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn certificate_wallet_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Driving licence$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Driving licence$/i", app.screen().texts());
    app.press("text:/^Driving licence$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
