//! 2270 PpeCheck: generated from compose; renders and answers its checks.

use ely_industry::{ppe_check};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ppe_check().zone("Paint shop").items(vec!["Respirator".into()]).on_enter(move || said.set("enter".into())))))
}

#[test]
fn ppe_check_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RESPIRATOR").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CONFIRM ENTRY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:enter").unwrap(), "missing {}; on screen: {:?}", "text:said:enter", app.screen().texts());
}
