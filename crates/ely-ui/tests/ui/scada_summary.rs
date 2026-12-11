//! 2336 ScadaSummary: generated from compose; renders and answers its checks.

use ely_energy::{scada_summary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(scada_summary().rows(vec![vec!["Ridge Wind".into(), "84 MW".into(), "98%".into(), "2".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn scada_summary_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Ridge Wind").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
