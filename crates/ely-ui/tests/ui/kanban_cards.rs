//! 2240 KanbanCards: generated from compose; renders and answers its checks.

use ely_industry::{kanban_cards};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(kanban_cards().parts(vec!["M8 bolt".into(), "Gasket".into()]).bins(vec!["200 pcs".into(), "50 pcs".into()]).empty(2).on_pull(move |i: &u32| said.set(format!("pull {i}").into())))))
}

#[test]
fn kanban_cards_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/Gasket/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pull 1").unwrap(), "missing {}; on screen: {:?}", "text:said:pull 1", app.screen().texts());
}
