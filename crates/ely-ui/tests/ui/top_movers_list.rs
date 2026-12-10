//! 0372 TopMoversList: generated from compose; renders and answers its checks.

use ely_finance::{top_movers_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(top_movers_list().boards(vec![vec!["NVDA|+6.1%".into()], vec!["INTC|-4.2%".into()]])
    .on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn top_movers_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NVDA").unwrap(), "missing {}; on screen: {:?}", "text:NVDA", app.screen().texts());
    app.press("text:LOSERS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:INTC").unwrap(), "missing {}; on screen: {:?}", "text:INTC", app.screen().texts());
    app.press("text:INTC").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
