//! 2432 CityOperationsWall: generated from compose; renders and answers its checks.

use ely_gov::{city_operations_wall};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(city_operations_wall().items(vec!["Open cases".into()]).values(vec!["128".into()]).trend(vec![4.0, 9.0]).hours(vec!["08".into(), "09".into()]).alerts(vec!["WARN: Water main pressure low".into()]))))
}

#[test]
fn city_operations_wall_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^128$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^128$/i", app.screen().texts());
    assert!(app.screen().matches("text:/Water main pressure low/i").unwrap(), "missing {}; on screen: {:?}", "text:/Water main pressure low/i", app.screen().texts());
}
