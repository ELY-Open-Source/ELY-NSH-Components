//! 2245 InspectionForm: generated from compose; renders and answers its checks.

use ely_industry::{inspection_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(inspection_form().part("Bracket B-12").rows(vec![vec!["Length".into(), "120".into(), "0.2".into(), "120.1".into()]]).on_submit(move || said.set("submit".into())))))
}

#[test]
fn inspection_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/1/").unwrap(), "missing {}; on screen: {:?}", "text:/1/", app.screen().texts());
    app.press("text:SUBMIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:submit").unwrap(), "missing {}; on screen: {:?}", "text:said:submit", app.screen().texts());
}
