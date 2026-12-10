//! 1227 ErDiagram: generated from compose; renders and answers its checks.

use ely_devtools::{er_diagram};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(er_diagram().tables(vec!["users".into(), "orders".into()]).columns(vec!["id".into(), "user_id".into()]).owners(vec![0, 1]).types(vec!["int".into(), "int".into()]).relations(vec!["orders.user_id → users.id".into()]).on_table(move |i: &u32| said.set(format!("t {i}").into())))))
}

#[test]
fn er_diagram_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:INSPECT >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:t 1").unwrap(), "missing {}; on screen: {:?}", "text:said:t 1", app.screen().texts());
}
