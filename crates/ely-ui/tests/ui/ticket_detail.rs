//! 1146 TicketDetail: generated from compose; renders and answers its checks.

use ely_saas::{ticket_detail};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(ticket_detail().subject("Cannot log in").requester(vec!["Ana".into(), "ana@acme.io".into(), "Team".into()]).authors(vec!["Ana".into()]).messages(vec!["Locked out".into()]).times(vec!["09:12".into()]).on_resolve(move || said.set("resolve".into())))))
}

#[test]
fn ticket_detail_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ana@acme.io").unwrap(), "missing {}; on screen: {:?}", "text:ana@acme.io", app.screen().texts());
    app.press("text:RESOLVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resolve").unwrap(), "missing {}; on screen: {:?}", "text:said:resolve", app.screen().texts());
}
