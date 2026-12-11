//! 2620 OutputSchemaView: generated from compose; renders and answers its checks.

use ely_ai::{output_schema_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(output_schema_view().schema("{\"type\": \"object\"}").example("{\"booked\": 2}"))))
}

#[test]
fn output_schema_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EXAMPLE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/booked/").unwrap(), "missing {}; on screen: {:?}", "text:/booked/", app.screen().texts());
}
