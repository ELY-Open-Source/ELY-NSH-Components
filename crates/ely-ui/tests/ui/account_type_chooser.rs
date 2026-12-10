//! 0575 AccountTypeChooser: generated from compose; renders and answers its checks.

use ely_banking::{account_type_chooser};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(account_type_chooser().types(vec!["BASIC".into(), "PLUS".into()]).features(vec![vec!["0%".into()], vec!["2%".into()]])
    .on_choose(move |i: &u32| said.set(format!("choose {i}").into()))))
}

#[test]
fn account_type_chooser_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:0%").unwrap(), "missing {}; on screen: {:?}", "text:0%", app.screen().texts());
    app.press("text:PLUS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:2%").unwrap(), "missing {}; on screen: {:?}", "text:2%", app.screen().texts());
    app.press("text:CONTINUE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:choose 1").unwrap(), "missing {}; on screen: {:?}", "text:said:choose 1", app.screen().texts());
}
