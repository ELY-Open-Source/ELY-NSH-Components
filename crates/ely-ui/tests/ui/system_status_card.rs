//! 1073 SystemStatusCard: generated from compose; renders and answers its checks.

use ely_saas::{system_status_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(system_status_card().services(vec!["API".into()]).states(vec![1]).uptime(vec![99.9, 99.5]).on_open(move || said.set("open".into()))))
}

#[test]
fn system_status_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:API").unwrap(), "missing {}; on screen: {:?}", "text:API", app.screen().texts());
    app.press("text:Open status page").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open").unwrap(), "missing {}; on screen: {:?}", "text:said:open", app.screen().texts());
}
