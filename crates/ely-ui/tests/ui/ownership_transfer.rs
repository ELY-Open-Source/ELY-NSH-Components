//! 1101 OwnershipTransfer: generated from compose; renders and answers its checks.

use ely_saas::{ownership_transfer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(ownership_transfer().workspace("Nord").people(vec!["Ana".into(), "Ben".into()]))))
}

#[test]
fn ownership_transfer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Your role will change to Admin immediately after transfer.").unwrap(), "missing {}; on screen: {:?}", "text:Your role will change to Admin immediately after transfer.", app.screen().texts());
    app.press("text:BEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:HOLD TO TRANSFER").unwrap(), "missing {}; on screen: {:?}", "text:HOLD TO TRANSFER", app.screen().texts());
}
