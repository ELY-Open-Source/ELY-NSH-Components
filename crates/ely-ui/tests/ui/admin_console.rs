//! 1156 AdminConsole: generated from compose; renders and answers its checks.

use ely_saas::{admin_console};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(admin_console().accounts(vec!["Acme".into()]).owners(vec!["ana@acme.io".into()]).plans(vec!["Team".into()]).seats(vec![12]).lines(vec!["INFO: trial extended".into()]))))
}

#[test]
fn admin_console_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/ana@acme\\.io/").unwrap(), "missing {}; on screen: {:?}", "text:/ana@acme\\.io/", app.screen().texts());
    assert!(app.screen().matches("text:/trial extended/").unwrap(), "missing {}; on screen: {:?}", "text:/trial extended/", app.screen().texts());
}
