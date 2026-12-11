//! 2371 CounterpartyList: generated from compose; renders and answers its checks.

use ely_energy::{counterparty_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(counterparty_list().names(vec!["Nordic Power AS".into(), "Alpen Trading".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn counterparty_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Alpen Trading").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
