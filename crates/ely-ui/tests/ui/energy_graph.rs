//! 1708 EnergyGraph: generated from compose; renders and answers its checks.

use ely_car::{energy_graph};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(energy_graph().days(vec!["Mon".into()]).values(vec![vec![8.0], vec![2.0], vec![1.0]]).on_range(move |i: &u32| said.set(format!("range {i}").into())))))
}

#[test]
fn energy_graph_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:WEEK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:range 1").unwrap(), "missing {}; on screen: {:?}", "text:said:range 1", app.screen().texts());
}
