//! 2229 OperatorLogin: generated from compose; renders and answers its checks.

use ely_industry::{operator_login};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(operator_login().station("Weld 2").error("Badge not found").on_scan(move || said.set("scan".into())))))
}

#[test]
fn operator_login_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Weld 2/i").unwrap(), "missing {}; on screen: {:?}", "text:/Weld 2/i", app.screen().texts());
    assert!(app.screen().matches("text:/^Badge not found$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Badge not found$/i", app.screen().texts());
    app.press("text:SCAN BADGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:scan").unwrap(), "missing {}; on screen: {:?}", "text:said:scan", app.screen().texts());
}
