//! 0528 WalletProvisioning: generated from compose; renders and answers its checks.

use ely_banking::{wallet_provisioning};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(wallet_provisioning().card("DEBIT 4821").devices(vec!["PHONE".into(), "WATCH".into()]).on_add(move |i: &u32| said.set(format!("add {i}").into()))))
}

#[test]
fn wallet_provisioning_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Accept wallet terms").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:ADD TO WALLET").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add 0").unwrap(), "missing {}; on screen: {:?}", "text:said:add 0", app.screen().texts());
}
