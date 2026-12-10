//! 2260 CustomerComplaint: generated from compose; renders and answers its checks.

use ely_industry::{customer_complaint};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(customer_complaint().customer("Nordtek AB").product("Pump PX-40").text("Seal weeps after 200 h").stage(1).on_respond(move || said.set("respond".into())))))
}

#[test]
fn customer_complaint_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Seal weeps after 200 h").unwrap(), "missing {}; on screen: {:?}", "text:Seal weeps after 200 h", app.screen().texts());
    app.press("text:RESPOND").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:respond").unwrap(), "missing {}; on screen: {:?}", "text:said:respond", app.screen().texts());
}
