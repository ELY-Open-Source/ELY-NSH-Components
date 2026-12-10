//! 0485 AccountSwitcher: generated from compose; renders and answers its checks.

use ely_banking::{account_switcher};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(account_switcher().names(vec!["CHECKING".into(), "SAVINGS".into()]).balances(vec!["$1".into(), "$2".into()])))
}

#[test]
fn account_switcher_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CHECKING").unwrap(), "missing {}; on screen: {:?}", "text:CHECKING", app.screen().texts());
    app.press("text:CHECKING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:SAVINGS · $2").unwrap(), "missing {}; on screen: {:?}", "text:SAVINGS · $2", app.screen().texts());
}
