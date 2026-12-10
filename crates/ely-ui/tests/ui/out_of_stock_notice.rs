//! 0642 OutOfStockNotice: generated from compose; renders and answers its checks.

use ely_commerce::{out_of_stock_notice};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(out_of_stock_notice().product("LAMP").email("ana@nord.example").on_notify(move |e: &String| said.set(format!("notify {e}").into()))))
}

#[test]
fn out_of_stock_notice_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NOTIFY ME").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:notify ana@nord.example").unwrap(), "missing {}; on screen: {:?}", "text:said:notify ana@nord.example", app.screen().texts());
    assert!(app.screen().matches("text:ALERT SET").unwrap(), "missing {}; on screen: {:?}", "text:ALERT SET", app.screen().texts());
}
