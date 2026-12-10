//! 2244 DefectPareto: generated from compose; renders and answers its checks.

use ely_industry::{defect_pareto};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(defect_pareto().defects(vec!["Scratch".into(), "Dent".into()]).counts(vec![60.0, 40.0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn defect_pareto_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^60%$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^60%$/i", app.screen().texts());
    app.press("text:Dent").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
