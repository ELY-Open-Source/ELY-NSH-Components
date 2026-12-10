//! 1845 MessageGroup: generated from compose; renders and answers its checks.

use ely_social::{message_group};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(message_group().author("Mara").time("09:12").messages(vec!["Morning".into(), "Coffee at ten?".into()]))))
}

#[test]
fn message_group_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Coffee at ten?").unwrap(), "missing {}; on screen: {:?}", "text:Coffee at ten?", app.screen().texts());
}
