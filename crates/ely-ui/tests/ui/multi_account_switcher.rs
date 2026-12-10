//! 0413 MultiAccountSwitcher: generated from compose; renders and answers its checks.

use ely_finance::{multi_account_switcher};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(multi_account_switcher().accounts(vec!["INDIVIDUAL".into(), "IRA".into()]).kinds(vec!["MARGIN".into(), "CASH".into()]).values(vec!["$12,000".into(), "$48,000".into()])))
}

#[test]
fn multi_account_switcher_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$12,000").unwrap(), "missing {}; on screen: {:?}", "text:$12,000", app.screen().texts());
    assert!(app.screen().matches("text:MARGIN").unwrap(), "missing {}; on screen: {:?}", "text:MARGIN", app.screen().texts());
}
