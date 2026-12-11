//! 2424 PermitStatus: generated from compose; renders and answers its checks.

use ely_gov::{permit_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(permit_status().permit("Street vending").number("PV-30418").state(1).left(20).term(365).conditions(vec!["Hours 08-20".into()]).on_renew(move || said.set("renew".into())))))
}

#[test]
fn permit_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Hours 08-20$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Hours 08-20$/i", app.screen().texts());
    assert!(app.screen().matches("text:EXPIRING").unwrap(), "missing {}; on screen: {:?}", "text:EXPIRING", app.screen().texts());
    app.press("text:RENEW PERMIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:renew").unwrap(), "missing {}; on screen: {:?}", "text:said:renew", app.screen().texts());
}
