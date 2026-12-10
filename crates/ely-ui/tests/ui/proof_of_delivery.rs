//! 0710 ProofOfDelivery: generated from compose; renders and answers its checks.

use ely_logistics::{proof_of_delivery};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(proof_of_delivery().details(vec!["14:02".into(), "A. BERG".into(), "FRONT DOOR".into()]).code("POD-77").on_download(move || said.set("download".into()))))
}

#[test]
fn proof_of_delivery_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:A. BERG").unwrap(), "missing {}; on screen: {:?}", "text:A. BERG", app.screen().texts());
    app.press("text:DOWNLOAD POD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:download").unwrap(), "missing {}; on screen: {:?}", "text:said:download", app.screen().texts());
}
