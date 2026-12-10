//! 0648 OrderDetail: generated from compose; renders and answers its checks.

use ely_commerce::{order_detail};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_detail().details(vec!["NS-1".into()]).rows(vec![vec!["LAMP".into(), "1".into(), "49.00".into()]]).events(vec!["PLACED".into()]).times(vec!["09:41".into()]).on_help(move || said.set("help".into()))))
}

#[test]
fn order_detail_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LAMP").unwrap(), "missing {}; on screen: {:?}", "text:LAMP", app.screen().texts());
    app.press("text:ORDER HELP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:help").unwrap(), "missing {}; on screen: {:?}", "text:said:help", app.screen().texts());
}
