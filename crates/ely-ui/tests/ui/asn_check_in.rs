//! 0725 AsnCheckIn: generated from compose; renders and answers its checks.

use ely_logistics::{asn_check_in};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(asn_check_in().rows(vec![vec!["LP-1".into(), "LAMP".into(), "10".into(), "8".into()]]).on_confirm(move || said.set("confirm".into()))))
}

#[test]
fn asn_check_in_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SHORTAGE DETECTED").unwrap(), "missing {}; on screen: {:?}", "text:SHORTAGE DETECTED", app.screen().texts());
    app.press("text:POST RECEIPT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:confirm").unwrap(), "missing {}; on screen: {:?}", "text:said:confirm", app.screen().texts());
}
