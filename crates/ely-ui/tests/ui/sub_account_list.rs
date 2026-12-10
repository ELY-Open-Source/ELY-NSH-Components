//! 0492 SubAccountList: generated from compose; renders and answers its checks.

use ely_banking::{sub_account_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sub_account_list().rows(vec![vec!["MAIN".into(), "$9".into()]]).depths(vec![0]).on_add(move || said.set("add".into()))))
}

#[test]
fn sub_account_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:MAIN").unwrap(), "missing {}; on screen: {:?}", "text:MAIN", app.screen().texts());
    app.press("text:NEW SUB-ACCOUNT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add").unwrap(), "missing {}; on screen: {:?}", "text:said:add", app.screen().texts());
}
