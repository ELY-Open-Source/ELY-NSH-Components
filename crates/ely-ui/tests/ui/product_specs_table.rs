//! 0597 ProductSpecsTable: generated from compose; renders and answers its checks.

use ely_commerce::{product_specs_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product_specs_table().groups(vec!["POWER".into(), "SIZE".into()]).counts(vec![1, 1]).terms(vec!["WATTS".into(), "HEIGHT".into()]).details(vec!["9 W".into(), "42 cm".into()])))
}

#[test]
fn product_specs_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:9 W").unwrap(), "missing {}; on screen: {:?}", "text:9 W", app.screen().texts());
    app.press("text:SIZE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:42 cm").unwrap(), "missing {}; on screen: {:?}", "text:42 cm", app.screen().texts());
}
