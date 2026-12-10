//! 0512 TransferTemplateList: generated from compose; renders and answers its checks.

use ely_banking::{transfer_template_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transfer_template_list().titles(vec!["RENT".into()]).meta(vec!["$900".into()]).on_new(move || said.set("new".into()))))
}

#[test]
fn transfer_template_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:RENT").unwrap(), "missing {}; on screen: {:?}", "text:RENT", app.screen().texts());
    app.press("text:NEW TEMPLATE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:new").unwrap(), "missing {}; on screen: {:?}", "text:said:new", app.screen().texts());
}
